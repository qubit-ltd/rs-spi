// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Errors and diagnostics produced by provider validation, registration,
//! selection, and service creation.
//!
//! Match validation failures directly and retain a wildcard arm for future
//! variants:
//!
//! ```rust
//! use qubit_spi::ProviderSelector;
//! use qubit_spi::error::ProviderSelectorError;
//!
//! let error = ProviderSelector::parse("bad selector")
//!     .expect_err("the selector contains whitespace");
//! match error {
//!     ProviderSelectorError::Invalid { normalized, .. } => {
//!         assert_eq!("bad selector", normalized.as_ref());
//!     }
//!     ProviderSelectorError::Empty { .. } => unreachable!(),
//!     _ => {}
//! }
//! ```
//!
//! Opaque error structs (such as [`ProviderCreationError`]) and validation or
//! resolution error variants marked `#[non_exhaustive]` cannot be assembled by
//! downstream crates. Domain-facade registries may construct
//! [`RegistryMutationError`] variants as needed. In `0.14.x`,
//! `ProviderInventoryBuildError`, enabled by the `inventory` feature, retains
//! its current variant shape; callers should use its accessors and retain `..`
//! in variant patterns for forward compatibility.
//!
//! ```compile_fail
//! use qubit_spi::error::ProviderCreationError;
//! use qubit_spi::ProviderCreationTermination;
//!
//! let _ = ProviderCreationError::<std::io::Error> {
//!     attempts: Box::new([]),
//!     termination: ProviderCreationTermination::Exhausted,
//! };
//! ```

mod provider_attempt_failure;
mod provider_creation_error;
mod provider_descriptor_error;
mod provider_failure;
mod provider_failure_kind;
mod provider_id_error;
#[cfg(feature = "inventory")]
mod provider_inventory_build_error;
mod provider_resolution_error;
mod provider_selection_build_error;
mod provider_selector_error;
mod registry_mutation_error;

pub use provider_attempt_failure::ProviderAttemptFailure;
pub use provider_creation_error::ProviderCreationError;
pub use provider_descriptor_error::ProviderDescriptorError;
pub use provider_failure::ProviderFailure;
pub use provider_failure_kind::ProviderFailureKind;
pub use provider_id_error::ProviderIdError;
#[cfg(feature = "inventory")]
pub use provider_inventory_build_error::ProviderInventoryBuildError;
pub use provider_resolution_error::ProviderResolutionError;
pub use provider_selection_build_error::ProviderSelectionBuildError;
pub use provider_selector_error::ProviderSelectorError;
pub use registry_mutation_error::RegistryMutationError;
