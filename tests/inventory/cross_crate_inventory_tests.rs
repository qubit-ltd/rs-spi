// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Cross-crate linking checks for provider inventory macros.

use std::path::Path;

use crate::common::inventory_fixture;

/// Verifies that an explicit provider-crate link anchor discovers its provider.
#[test]
fn test_linked_sync_discovers_provider_from_another_crate() {
    assert_fixture_succeeds("linked_sync");
}

/// Verifies that an unreferenced Cargo dependency does not enter the registry.
#[test]
fn test_unlinked_beta_is_not_discovered() {
    assert_fixture_succeeds("unlinked_beta");
}

/// Verifies that duplicate providers fail during registry construction.
#[test]
fn test_duplicate_provider_reports_its_submission_source() {
    assert_fixture_succeeds("duplicate_sync");
}

/// Verifies that an asynchronously discovered provider can create a service.
#[test]
fn test_linked_async_provider_creates_service() {
    assert_fixture_succeeds("linked_async");
}

/// Verifies that declaration and submission macros work through a renamed SPI
/// dependency.
#[test]
fn test_renamed_spi_dependency_preserves_macro_hygiene() {
    assert_fixture_succeeds("renamed_spi");
}

/// Runs one fixture test and checks that Cargo does not pollute fixture
/// sources.
///
/// # Parameters
///
/// * `test` - Consumer test target encoding one independent linking graph.
fn assert_fixture_succeeds(test: &str) {
    let output = inventory_fixture::run(test);

    assert!(
        output.status.success(),
        "{test} fixture failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "{test} fixture did not report a passing test: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        !Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/provider_inventory/target")
            .exists(),
        "fixture sources must not retain a Cargo target directory"
    );
}
