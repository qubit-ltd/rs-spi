// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use provider_alpha as _;
use provider_duplicate as _;
use service_contract::sync_providers::build_registry;

#[test]
fn test_duplicate_provider_reports_its_submission_source_and_conflict() {
    let error = build_registry().expect_err("duplicate alpha provider should fail registry construction");

    assert_eq!("provider-duplicate", error.source_location().crate_name());
    assert!(
        error
            .registration_error()
            .expect("selector conflict has a registration error")
            .to_string()
            .contains("alpha")
    );
}
