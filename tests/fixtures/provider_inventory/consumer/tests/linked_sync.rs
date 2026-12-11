use provider_alpha as _;
use service_contract::sync_providers::build_registry;
use spi::ProviderSelection;

#[test]
fn explicitly_linked_provider_is_discovered_and_creates_service() {
    let registry = build_registry().expect("alpha should register");
    let resolver = registry
        .resolve_selected(&ProviderSelection::named("alpha").expect("selector should be valid"))
        .expect("alpha should resolve");

    assert_eq!("alpha", resolver.create().expect("alpha should create"));
}
