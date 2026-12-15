use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::clone::Clone;
use std::mem::drop;
use std::option::Option::Some;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;
use crate::e::init_request::InitRequest::Started;

#[test]
fn dropped_ticket_returns_to_uninitialized() {
    let loader = CountingLoader::ok();
    let registry = registry_with("m", Ram, loader.clone());
    let now = Instant::now();
    match registry.request_init("m", 1, now) {
        Started(ticket) => drop(ticket),
        _ => panic!("expected Started"),
    }
    assert_eq!(registry.state("m"), Some(ResourceState::Uninitialized));
    assert_eq!(loader.calls(), 0);
    assert!(matches!(registry.request_init("m", 2, now), InitRequest::Started(_)));
}
