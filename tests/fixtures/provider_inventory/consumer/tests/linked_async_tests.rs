// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use provider_async as _;
use spi::ProviderSelection;

#[test]
fn test_linked_async_provider_creates_service() {
    let registry = service_contract::async_providers::build_registry().expect("async provider should register");
    let resolver = registry
        .resolve_selected(&ProviderSelection::named("async").expect("selector should be valid"))
        .expect("async provider should resolve");
    let output = futures::executor::block_on(resolver.create()).expect("async provider should create");

    assert_eq!("async", output);
}
