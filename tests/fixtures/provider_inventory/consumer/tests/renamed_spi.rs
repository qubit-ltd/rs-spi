use provider_alpha as _;
use provider_beta as _;
use service_contract::sync_providers::build_registry;
use spi::ProviderSelection;

#[test]
fn renamed_spi_dependency_preserves_macro_hygiene_and_collection() {
    let registry = build_registry().expect("alpha should register");

    assert_eq!(
        vec!["alpha", "beta"],
        registry.provider_ids().iter().map(|id| id.as_str()).collect::<Vec<_>>(),
        "independently linked provider crates should share the collection"
    );
    let resolver = registry
        .resolve_selected(&ProviderSelection::named("alpha").expect("selector should be valid"))
        .expect("alpha should resolve through renamed dependency");
    assert_eq!("alpha", resolver.create().expect("alpha should create"));
}
