// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! App-selected Greeter composition from the README quick start.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use qubit_spi::ProviderDescriptor;
use qubit_spi::ProviderMetadata;
use qubit_spi::ProviderRegistry;
use qubit_spi::ProviderSelection;
use qubit_spi::ServiceProvider;
use qubit_spi::ServiceSpec;
use qubit_spi::SyncServiceSpec;
use qubit_spi::error::ProviderFailure;
use qubit_spi::provider_descriptor;

trait Greeter: Send + Sync {
    fn greet(&self, name: &str) -> String;
}

#[derive(Clone)]
struct GreeterConfig {
    prefix: String,
}

impl Default for GreeterConfig {
    fn default() -> Self {
        Self {
            prefix: "Hello".to_owned(),
        }
    }
}

#[derive(Debug)]
struct GreeterError;

impl fmt::Display for GreeterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("greeter provider failed")
    }
}

impl Error for GreeterError {}

struct GreeterSpec;

impl ServiceSpec for GreeterSpec {
    type Config = GreeterConfig;
    type Error = GreeterError;
}

impl SyncServiceSpec for GreeterSpec {
    type Output = Arc<dyn Greeter>;
}

struct FriendlyGreeter {
    prefix: String,
}

impl Greeter for FriendlyGreeter {
    fn greet(&self, name: &str) -> String {
        format!("{}, {}!", self.prefix, name)
    }
}

struct FriendlyGreeterProvider;

impl ServiceProvider<GreeterSpec> for FriendlyGreeterProvider {
    fn create_configured(&self, config: &GreeterConfig) -> Result<Arc<dyn Greeter>, ProviderFailure<GreeterError>> {
        Ok(Arc::new(FriendlyGreeter {
            prefix: config.prefix.clone(),
        }))
    }
}

impl ProviderMetadata for FriendlyGreeterProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        provider_descriptor!("friendly", priority: 100)
    }
}

fn consume(registry: &ProviderRegistry<GreeterSpec>) -> Result<String, Box<dyn Error>> {
    let provider = registry.resolve()?;
    let greeter = provider.create()?;
    Ok(greeter.greet("Rust"))
}

/// Composes the app-selected provider and returns the greeting consumers see.
pub fn greeting() -> Result<String, Box<dyn Error>> {
    let registry = ProviderRegistry::<GreeterSpec>::default();
    registry.register(FriendlyGreeterProvider)?;
    registry.set_default_selection(ProviderSelection::named("friendly")?)?;
    consume(&registry)
}

#[cfg(test)]
#[test]
fn test_greeter_composition_returns_documented_greeting() {
    assert_eq!("Hello, Rust!", greeting().expect("composition succeeds"));
}

#[cfg(not(test))]
fn main() -> Result<(), Box<dyn Error>> {
    println!("{}", greeting()?);
    Ok(())
}
