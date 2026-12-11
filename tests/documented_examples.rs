// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Cargo tests for runnable examples linked from the README and user guides.

#[path = "../examples/greeter_composition.rs"]
mod greeter_composition;
#[path = "../examples/sync_consumer.rs"]
mod sync_consumer;
#[path = "../examples/async_consumer.rs"]
mod async_consumer;

/// The app-selected provider is visible through the library consumer.
#[test]
fn test_greeter_composition_returns_documented_greeting() {
    assert_eq!("Hello, Rust!", greeter_composition::greeting().expect("composition succeeds"));
}

/// The synchronous consumer preserves fallback, snapshots and diagnostics.
#[test]
fn test_sync_consumer_scenario_assertions_pass() {
    sync_consumer::run().expect("synchronous consumer scenario succeeds");
}

/// The asynchronous consumer creates the selected service through its executor.
#[test]
fn test_async_consumer_scenario_assertions_pass() {
    async_consumer::run().expect("asynchronous consumer scenario succeeds");
}
