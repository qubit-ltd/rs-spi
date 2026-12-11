// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Synchronous consumer scenario from the user guide.

use std::error::Error;
use std::io;

use qubit_spi::FallbackPolicy;
use qubit_spi::ProviderCreationTermination;
use qubit_spi::ProviderDescriptor;
use qubit_spi::ProviderMetadata;
use qubit_spi::ProviderRegistry;
use qubit_spi::ProviderSelection;
use qubit_spi::ServiceProvider;
use qubit_spi::ServiceSpec;
use qubit_spi::SyncServiceSpec;
use qubit_spi::error::ProviderFailure;
use qubit_spi::error::ProviderFailureKind;
use qubit_spi::provider_descriptor;

struct Greeting;

impl ServiceSpec for Greeting {
    type Config = String;
    type Error = io::Error;
}

impl SyncServiceSpec for Greeting {
    type Output = String;
}

struct Backend {
    remote: bool,
}

impl ProviderMetadata for Backend {
    fn descriptor(&self) -> ProviderDescriptor {
        if self.remote {
            provider_descriptor!("remote", aliases: ["network"], priority: 100)
        } else {
            provider_descriptor!("local", aliases: ["disk"])
        }
    }
}

impl ServiceProvider<Greeting> for Backend {
    fn create_configured(&self, name: &String) -> Result<String, ProviderFailure<io::Error>> {
        if self.remote {
            return Err(ProviderFailure::unavailable(io::Error::new(
                io::ErrorKind::NotConnected,
                "remote greeting service is offline",
            )));
        }
        if name.is_empty() {
            return Err(ProviderFailure::invalid_configuration(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a name is required",
            )));
        }
        Ok(format!("Hello, {name}!"))
    }
}

/// Runs the synchronous scenario assertions used by the user guide.
pub fn run() -> Result<(), Box<dyn Error>> {
    let registry = ProviderRegistry::<Greeting>::default();
    registry.register(Backend { remote: true })?;
    registry.register(Backend { remote: false })?;
    let config = String::from("Rust");
    let chain =
        ProviderSelection::chain([" NETWORK ", "disk", "local"])?.with_fallback_policy(FallbackPolicy::OnAbsence);
    registry.set_default_selection(chain.clone())?;
    let (captured, result) = registry.resolve_default_snapshot();
    assert_eq!(chain, captured);
    let snapshot = result?;
    registry.set_default_selection(ProviderSelection::named("remote")?)?;
    assert_eq!("Hello, Rust!", snapshot.create_configured(&config)?);

    let error = match registry.resolve()?.create_configured(&config) {
        Ok(_) => return Err(io::Error::other("expected remote provider to be unavailable").into()),
        Err(error) => error,
    };
    assert_eq!(ProviderCreationTermination::Exhausted, error.termination());
    assert!(error.is_absence());
    for attempt in error.attempts() {
        assert_eq!("remote", attempt.provider_id().as_str());
        assert_eq!(ProviderFailureKind::Unavailable, attempt.failure().kind());
        assert_eq!(io::ErrorKind::NotConnected, attempt.failure().error().kind());
        assert!(attempt.source().is_some());
        assert!(!attempt.failure().error().to_string().is_empty());
    }
    let stopped = match registry
        .resolve_selected(&ProviderSelection::auto().with_fallback_policy(FallbackPolicy::Never))?
        .create_configured(&config)
    {
        Ok(_) => return Err(io::Error::other("expected Never policy to stop before local").into()),
        Err(error) => error,
    };
    assert_eq!(ProviderCreationTermination::StoppedByPolicy, stopped.termination());
    let failed = match snapshot.create_configured(&String::new()) {
        Ok(_) => return Err(io::Error::other("expected local provider to reject an empty name").into()),
        Err(error) => error,
    };
    assert_eq!(2, failed.attempts().len());
    assert!(!failed.is_absence());
    assert_eq!("local", failed.decisive_attempt().provider_id().as_str());
    assert!(
        registry
            .resolve_selected(&ProviderSelection::chain(["missing", "local"])?)
            .is_err()
    );
    assert_eq!(
        "Hello, Rust!",
        registry
            .resolve_selected(&ProviderSelection::chain_allowing_missing(["missing", "disk"])?)?
            .create_configured(&config)?
    );
    Ok(())
}

#[cfg(test)]
#[test]
fn test_sync_consumer_scenario_assertions_pass() {
    run().expect("synchronous consumer scenario succeeds");
}

#[cfg(not(test))]
fn main() -> Result<(), Box<dyn Error>> {
    run()
}
