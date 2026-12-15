use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::clone::Clone;
use std::ops::Deref;
use std::option::Option::Some;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;

#[test]
fn first_request_starts_and_run_makes_ready() {
    let loader = CountingLoader::ok();
    let registry = registry_with("m", Ram, loader.clone());
    let now = Instant::now();
    let ticket = match registry.request_init("m", 1, now) {
        Started(ticket) => ticket,
        _ => panic!("expected Started"),
    };
    assert_eq!(registry.state("m"), Some(ResourceState::Loading));
    assert!(matches!(registry.request_init("m", 2, now), InitRequest::Loading));
    ticket.run(now).unwrap();
    assert_eq!(registry.state("m"), Some(ResourceState::Ready));
    assert!(registry.is_loaded("m"));
    assert_eq!(loader.calls(), 1);
    match registry.request_init("m", 3, now) {
        Ready(lease) => assert_eq!(** lease.handle(), 0),
        _ => panic!("expected Ready"),
    }
    assert_eq!(loader.calls(), 1);
}
