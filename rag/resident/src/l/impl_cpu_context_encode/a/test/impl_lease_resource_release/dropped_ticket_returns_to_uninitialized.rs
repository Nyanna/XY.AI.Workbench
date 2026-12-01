#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::clone::Clone;
use std::mem::drop;
use std::option::Option::Some;
use std::time::Instant;

#[test]
fn dropped_ticket_returns_to_uninitialized() {
    let loader = CountingLoader::ok();
    let registry = registry_with("m", MemoryClass::Ram, loader.clone());
    let now = Instant::now();
    match registry.request_init("m", 1, now) {
        InitRequest::Started(ticket) => drop(ticket),
        _ => panic!("expected Started"),
    }
    assert_eq!(registry.state("m"), Some(ResourceState::Uninitialized));
    assert_eq!(loader.calls(), 0);
    assert!(matches!(registry.request_init("m", 2, now), InitRequest::Started(_)));
}
