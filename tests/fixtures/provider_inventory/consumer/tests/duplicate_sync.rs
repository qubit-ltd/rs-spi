use provider_alpha as _;
use provider_duplicate as _;

#[test]
fn duplicate_provider_reports_its_submission_source_and_conflict() {
    let error = service_contract::sync_providers::build_registry()
        .expect_err("duplicate alpha provider should fail registry construction");

    assert_eq!("provider-duplicate", error.source_location().crate_name());
    assert!(
        error
            .registration_error()
            .expect("selector conflict has a registration error")
            .to_string()
            .contains("alpha")
    );
}
