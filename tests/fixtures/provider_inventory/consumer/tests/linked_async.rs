use provider_async as _;
use spi::ProviderSelection;

#[test]
fn linked_async_provider_creates_service() {
    let registry = service_contract::async_providers::build_registry()
        .expect("async provider should register");
    let resolver = registry
        .resolve_selected(&ProviderSelection::named("async").expect("selector should be valid"))
        .expect("async provider should resolve");
    let output = futures::executor::block_on(resolver.create())
        .expect("async provider should create");

    assert_eq!("async", output);
}
