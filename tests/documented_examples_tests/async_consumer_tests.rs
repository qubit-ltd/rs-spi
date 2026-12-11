// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Asynchronous consumer scenario from the user guide.

use qubit_spi::AsyncProviderRegistry;
use qubit_spi::AsyncServiceProvider;
use qubit_spi::AsyncServiceSpec;
use qubit_spi::ProviderDescriptor;
use qubit_spi::ProviderFuture;
use qubit_spi::ProviderMetadata;
use qubit_spi::ServiceSpec;
use qubit_spi::error::ProviderFailure;
use qubit_spi::provider_descriptor;

struct Greeting;

impl ServiceSpec for Greeting {
    type Config = String;
    type Error = std::io::Error;
}

impl AsyncServiceSpec for Greeting {
    type Output = String;
}

struct Friendly;

impl ProviderMetadata for Friendly {
    fn descriptor(&self) -> ProviderDescriptor {
        provider_descriptor!("friendly")
    }
}

impl AsyncServiceProvider<Greeting> for Friendly {
    fn create_configured<'a>(
        &'a self,
        name: &'a String,
    ) -> ProviderFuture<'a, Result<String, ProviderFailure<std::io::Error>>> {
        Box::pin(async move { Ok(format!("Hello, {name}!")) })
    }
}

/// Runs the asynchronous consumer and checks its observable result.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let registry = AsyncProviderRegistry::<Greeting>::default();
    registry.register(Friendly)?;
    let resolver = registry.resolve()?;
    let config = String::from("Rust");
    let output = futures::executor::block_on(resolver.create_configured(&config))?;
    assert_eq!("Hello, Rust!", output);
    Ok(())
}

#[cfg(test)]
#[test]
fn test_async_consumer_scenario_assertions_pass() {
    run().expect("asynchronous consumer scenario succeeds");
}

#[cfg(not(test))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    run()
}
