// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Shared registration, indexing, ordering, and selection algorithms.

use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::Arc;

use parking_lot::RwLock;
use parking_lot::RwLockReadGuard;
use parking_lot::RwLockWriteGuard;

use super::RegistryEntry;
use super::RegistryInner;
use super::ResolvedCandidates;
use crate::MissingProviderPolicy;
use crate::ProviderDescriptor;
use crate::ProviderId;
use crate::ProviderMetadata;
use crate::ProviderSelection;
use crate::ProviderSelector;
use crate::error::ProviderResolutionError;
use crate::error::RegistryMutationError;
use crate::selection::ProviderSelectionRepr;

/// Shared provider catalog independent of creation mode.
///
/// Synchronous lock acquisition may block while another thread holds a
/// competing catalog guard. Provider callbacks run outside these guards.
///
/// # Type Parameters
///
/// * `P` - Possibly unsized provider metadata contract stored by the catalog.
#[must_use = "the catalog handle must be retained to use the provider catalog"]
pub(crate) struct ProviderCatalog<P: ?Sized> {
    /// Synchronized provider entries and lookup indexes.
    inner: Arc<RwLock<RegistryInner<P>>>,
}

impl<P> ProviderCatalog<P>
where
    P: ProviderMetadata + ?Sized,
{
    /// Registers an already shared provider definition atomically.
    ///
    /// Provider-controlled metadata is obtained before the write lock is
    /// acquired.
    ///
    /// # Parameters
    ///
    /// * `provider` - Shared provider definition to register.
    ///
    /// # Returns
    ///
    /// `Ok(())` after successful registration.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryMutationError::Sealed`] before calling the descriptor
    /// callback when the catalog is already sealed. The callback runs outside
    /// the write lock and is followed by a second seal check under that lock;
    /// concurrent or reentrant sealing therefore rejects the outer
    /// registration. Reentrant callback changes remain. Duplicate selectors
    /// reject the provider without inserting any of its selectors.
    ///
    /// # Panics
    ///
    /// Propagates descriptor callback panics without applying this
    /// registration. Completed reentrant registrations are not rolled back.
    pub(crate) fn register_shared(&self, provider: Arc<P>) -> Result<(), RegistryMutationError> {
        if self.is_sealed() {
            return Err(RegistryMutationError::Sealed);
        }
        let descriptor = provider.descriptor();
        let canonical_selector = ProviderSelector::from(descriptor.id());
        let mut inner = self.write_inner();
        Self::ensure_mutable(&inner)?;

        Self::validate_selector(&inner, &canonical_selector, descriptor.id().as_str())?;
        for alias in descriptor.aliases() {
            Self::validate_selector(&inner, alias, descriptor.id().as_str())?;
        }

        let provider_id = descriptor.id().clone();
        inner.selector_ids.insert(canonical_selector, provider_id.clone());
        for alias in descriptor.aliases() {
            inner.selector_ids.insert(alias.clone(), provider_id.clone());
        }
        let priority = descriptor.priority();
        let inserted = inner.entries.try_insert(
            provider_id.clone(),
            (Reverse(priority), provider_id.clone()),
            RegistryEntry {
                descriptor: Arc::new(descriptor),
                provider,
            },
        );
        assert!(inserted.is_ok(), "validated provider ID must be unique");
        inner.registration_ids.push(provider_id);
        Ok(())
    }

    /// Returns descriptors and the default selection from one catalog snapshot.
    ///
    /// # Returns
    ///
    /// Owned provider descriptors and default selection cloned while one read
    /// lock represents the catalog state.
    #[must_use]
    pub(crate) fn metadata_snapshot(&self) -> (Vec<ProviderDescriptor>, ProviderSelection) {
        let inner = self.read_inner();
        let descriptors = Self::descriptors_from_inner(&inner);
        let default_selection = inner.default_selection.clone();
        (descriptors, default_selection)
    }

    /// Returns the current default selection snapshot.
    ///
    /// # Returns
    ///
    /// An owned snapshot of the current default selection.
    #[must_use]
    pub(crate) fn default_selection(&self) -> ProviderSelection {
        self.read_inner().default_selection.clone()
    }

    /// Reports whether catalog mutation has been disabled.
    ///
    /// # Returns
    ///
    /// `true` after sealing; otherwise `false`.
    #[must_use]
    pub(crate) fn is_sealed(&self) -> bool {
        self.read_inner().sealed
    }

    /// Replaces the selection used for future default resolutions.
    ///
    /// # Parameters
    ///
    /// * `selection` - New default selection stored in the catalog.
    ///
    /// # Returns
    ///
    /// `Ok(())` after storing the selection.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryMutationError::Sealed`] when the catalog no longer
    /// accepts mutations.
    pub(crate) fn set_default_selection(&self, selection: ProviderSelection) -> Result<(), RegistryMutationError> {
        let mut inner = self.write_inner();
        Self::ensure_mutable(&inner)?;
        inner.default_selection = selection;
        Ok(())
    }

    /// Prevents later catalog mutations while preserving reads and resolution.
    pub(crate) fn seal(&self) {
        self.write_inner().sealed = true;
    }

    /// Rejects a catalog mutation after the shared registry has been sealed.
    ///
    /// # Parameters
    ///
    /// * `inner` - Catalog state currently protected by the caller's write
    ///   lock.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the catalog still accepts mutations.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryMutationError::Sealed`] when startup configuration has
    /// already been finalized.
    fn ensure_mutable(inner: &RegistryInner<P>) -> Result<(), RegistryMutationError> {
        if inner.sealed {
            Err(RegistryMutationError::Sealed)
        } else {
            Ok(())
        }
    }

    /// Resolves one explicit selection against a single catalog snapshot.
    ///
    /// # Parameters
    ///
    /// * `selection` - Validated selection to resolve.
    ///
    /// # Returns
    ///
    /// A nonempty candidate snapshot and its fallback policy.
    ///
    /// # Errors
    ///
    /// Returns [`ProviderResolutionError`] when the selection cannot be
    /// resolved to a nonempty candidate snapshot.
    pub(crate) fn resolve_selected(
        &self,
        selection: &ProviderSelection,
    ) -> Result<ResolvedCandidates<P>, ProviderResolutionError> {
        Self::resolve_from_inner(&self.read_inner(), selection)
    }

    /// Resolves the current default selection and returns that selection with
    /// its candidates from one catalog snapshot.
    ///
    /// The selection is cloned while the same read lock is held that resolves
    /// the candidate providers. Callers can therefore validate the captured
    /// selection against their input before creating from the returned
    /// candidates without observing a mixed catalog state.
    ///
    /// # Returns
    ///
    /// The captured selection paired with its resolved candidates or resolution
    /// error, both computed while the same read guard is held.
    #[must_use = "the snapshot is needed to use the resolved default selection"]
    pub(crate) fn resolve_default_snapshot(
        &self,
    ) -> (
        ProviderSelection,
        Result<ResolvedCandidates<P>, ProviderResolutionError>,
    ) {
        let inner = self.read_inner();
        let selection = inner.default_selection.clone();
        let candidates = Self::resolve_from_inner(&inner, &selection);
        (selection, candidates)
    }

    /// Returns descriptors in successful registration order.
    ///
    /// # Returns
    ///
    /// Owned descriptor snapshots in registration order.
    #[must_use]
    pub(crate) fn descriptors(&self) -> Vec<ProviderDescriptor> {
        Self::descriptors_from_inner(&self.read_inner())
    }

    /// Returns canonical provider IDs in successful registration order.
    ///
    /// # Returns
    ///
    /// Owned canonical IDs in registration order.
    #[must_use]
    pub(crate) fn provider_ids(&self) -> Vec<ProviderId> {
        self.read_inner().registration_ids.clone()
    }

    /// Returns the number of registered providers.
    ///
    /// # Returns
    ///
    /// The number of successful registrations.
    #[must_use]
    pub(crate) fn len(&self) -> usize {
        self.read_inner().entries.len()
    }

    /// Returns whether no provider is registered.
    ///
    /// # Returns
    ///
    /// `true` when the catalog has no provider; otherwise `false`.
    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Resolves a selection while one read lock represents the catalog
    /// snapshot.
    ///
    /// # Parameters
    ///
    /// * `inner` - Locked catalog state used as one consistent snapshot.
    /// * `selection` - Validated selection to resolve.
    ///
    /// # Returns
    ///
    /// A nonempty candidate snapshot and its fallback policy.
    ///
    /// # Errors
    ///
    /// Returns [`ProviderResolutionError`] when required providers are absent,
    /// no lenient-chain candidate exists, or automatic selection is empty.
    ///
    /// # Panics
    ///
    /// Panics if a selector refers to an entry missing from the canonical
    /// index.
    fn resolve_from_inner(
        inner: &RegistryInner<P>,
        selection: &ProviderSelection,
    ) -> Result<ResolvedCandidates<P>, ProviderResolutionError> {
        let entries = match selection.repr() {
            ProviderSelectionRepr::Named(selector) => {
                let provider_id = inner
                    .selector_ids
                    .get(selector)
                    .ok_or_else(|| ProviderResolutionError::unknown_providers(vec![selector.clone()]))?;
                vec![
                    inner
                        .entries
                        .get(provider_id)
                        .expect("registered selector must have an entry")
                        .clone(),
                ]
            }
            ProviderSelectionRepr::Chain {
                selectors,
                missing_policy,
            } => {
                let mut seen: HashSet<&ProviderId> = HashSet::with_capacity(selectors.len());
                let mut candidates = Vec::with_capacity(selectors.len());
                let mut missing = Vec::new();
                for selector in selectors {
                    let Some(provider_id) = inner.selector_ids.get(selector) else {
                        missing.push(selector.clone());
                        continue;
                    };
                    if seen.insert(provider_id) {
                        candidates.push(
                            inner
                                .entries
                                .get(provider_id)
                                .expect("registered selector must have an entry")
                                .clone(),
                        );
                    }
                }
                match missing_policy {
                    MissingProviderPolicy::Reject if !missing.is_empty() => {
                        return Err(ProviderResolutionError::unknown_providers(missing));
                    }
                    MissingProviderPolicy::Reject | MissingProviderPolicy::Ignore => {}
                }
                if candidates.is_empty() {
                    return Err(ProviderResolutionError::no_candidates(selectors.to_vec()));
                }
                candidates
            }
            ProviderSelectionRepr::Auto => {
                if inner.entries.is_empty() {
                    return Err(ProviderResolutionError::empty_registry());
                }
                inner.entries.values_ordered().cloned().collect()
            }
        };
        Ok(ResolvedCandidates {
            entries: entries.into_boxed_slice(),
            fallback_policy: selection.fallback_policy(),
        })
    }

    /// Ensures a normalized selector is not already claimed.
    ///
    /// # Parameters
    ///
    /// * `inner` - Catalog state whose selector index is checked.
    /// * `selector` - Normalized selector proposed by the new provider.
    /// * `provider` - Canonical ID of the provider being registered.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the selector is unclaimed.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryMutationError`] naming both providers when the
    /// selector is already claimed.
    fn validate_selector(
        inner: &RegistryInner<P>,
        selector: &ProviderSelector,
        provider: &str,
    ) -> Result<(), RegistryMutationError> {
        let Some(existing) = inner
            .selector_ids
            .get(selector)
            .and_then(|provider_id| inner.entries.get(provider_id))
        else {
            return Ok(());
        };
        Err(RegistryMutationError::duplicate_selector(
            selector.as_str(),
            existing.descriptor.id().as_str(),
            provider,
        ))
    }

    /// Acquires shared catalog state, blocking until conflicting writers
    /// release it.
    ///
    /// # Returns
    ///
    /// A read guard held until the caller drops it.
    fn read_inner(&self) -> RwLockReadGuard<'_, RegistryInner<P>> {
        self.inner.read()
    }

    /// Acquires exclusive catalog state, blocking until other guards are
    /// released.
    ///
    /// # Returns
    ///
    /// A write guard held until the caller drops it.
    fn write_inner(&self) -> RwLockWriteGuard<'_, RegistryInner<P>> {
        self.inner.write()
    }

    /// Clones metadata in registration order while the caller retains its read
    /// guard.
    ///
    /// # Parameters
    ///
    /// * `inner` - Catalog state protected by the caller's read lock.
    ///
    /// # Returns
    ///
    /// Independent descriptors in successful registration order.
    ///
    /// # Panics
    ///
    /// Panics if an internal registration ID has no corresponding entry.
    fn descriptors_from_inner(inner: &RegistryInner<P>) -> Vec<ProviderDescriptor> {
        inner
            .registration_ids
            .iter()
            .map(|provider_id| {
                inner
                    .entries
                    .get(provider_id)
                    .expect("registered provider ID must have an entry")
                    .descriptor
                    .as_ref()
                    .clone()
            })
            .collect()
    }
}

impl<P: ?Sized> Clone for ProviderCatalog<P> {
    /// Clones the catalog by sharing its synchronized state.
    ///
    /// # Returns
    ///
    /// A catalog handle observing the same synchronized state.
    #[inline]
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<P: ?Sized> Default for ProviderCatalog<P> {
    /// Creates an empty provider catalog.
    ///
    /// # Returns
    ///
    /// An empty catalog using automatic default selection.
    #[inline]
    fn default() -> Self {
        Self {
            inner: Arc::new(RwLock::new(RegistryInner::default())),
        }
    }
}
