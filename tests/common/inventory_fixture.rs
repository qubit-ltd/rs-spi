// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Subprocess support for the cross-crate inventory test fixture.

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;
use std::sync::OnceLock;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;

static TARGET_SEQUENCE: AtomicUsize = AtomicUsize::new(0);
const FIXTURE_TESTS: [&str; 5] = [
    "linked_sync",
    "unlinked_beta",
    "duplicate_sync",
    "linked_async",
    "renamed_spi",
];
static FIXTURE_OUTPUTS: OnceLock<BTreeMap<&'static str, Output>> = OnceLock::new();

/// Runs one fixture integration test from a shared, isolated Cargo build batch.
///
/// # Parameters
///
/// * `test` - Consumer integration test that checks one provider-linking case.
///
/// # Returns
///
/// The completed Cargo process output, including its captured standard streams.
///
/// # Panics
///
/// Panics when the fixture location cannot be resolved or Cargo cannot start.
pub(crate) fn run(test: &str) -> Output {
    assert!(FIXTURE_TESTS.contains(&test), "unknown fixture test: {test}");
    FIXTURE_OUTPUTS
        .get_or_init(run_all)
        .get(test)
        .expect("the fixture batch must contain every declared test")
        .clone()
}

/// Runs all fixture tests sequentially with one reusable temporary target.
fn run_all() -> BTreeMap<&'static str, Output> {
    let fixture_root = fixture_root();
    let target = TemporaryTargetDir::new("batch");
    let mut outputs = BTreeMap::new();
    for test in FIXTURE_TESTS {
        let output = Command::new(env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo")))
            .args(["test", "--quiet", "--offline", "--locked", "--test", test])
            .current_dir(&fixture_root)
            .env("CARGO_TARGET_DIR", target.path())
            .output()
            .expect("fixture Cargo process must start");
        outputs.insert(test, output);
    }
    outputs
}

/// Returns the root directory of the fixture workspace.
///
/// # Returns
///
/// The checked-in fixture workspace resolved from this crate's manifest root.
///
/// # Panics
///
/// Panics when Cargo's manifest-directory environment variable is absent.
fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("provider_inventory")
}

/// Removes one uniquely assigned temporary target directory when it goes out
/// of scope.
struct TemporaryTargetDir {
    path: PathBuf,
}

impl TemporaryTargetDir {
    /// Creates a target directory unique to this fixture process invocation.
    ///
    /// # Parameters
    ///
    /// * `purpose` - Test target name used only to make the temporary path
    ///   readable.
    ///
    /// # Returns
    ///
    /// An RAII cleanup guard for the allocated target directory.
    fn new(purpose: &str) -> Self {
        let sequence = TARGET_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!(
            "qubit-spi-provider-inventory-{}-{}-{sequence}",
            std::process::id(),
            purpose
        ));
        fs::create_dir(&path).expect("fixture temporary target directory must be unique");
        Self { path }
    }

    /// Returns the isolated target directory passed to the nested Cargo
    /// process.
    ///
    /// # Returns
    ///
    /// A borrowed filesystem path that Cargo may create and populate.
    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TemporaryTargetDir {
    /// Deletes only the temporary target directory allocated by this guard.
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.path) {
            if thread::panicking() {
                eprintln!(
                    "failed to remove fixture temporary target directory {}: {error}",
                    self.path.display()
                );
            } else {
                panic!("fixture temporary target directory must be removable: {error}");
            }
        }
    }
}
