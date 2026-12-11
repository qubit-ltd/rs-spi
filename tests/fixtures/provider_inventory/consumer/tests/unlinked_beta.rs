// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
use provider_alpha as _;
use service_contract::sync_providers::build_registry;

#[test]
fn test_dependency_without_link_anchor_is_not_discovered() {
    let registry = build_registry().expect("alpha should register");
    let ids = registry.provider_ids();

    assert_eq!(1, ids.len(), "only explicitly linked providers should register");
    assert_eq!("alpha", ids[0].as_str());
}
