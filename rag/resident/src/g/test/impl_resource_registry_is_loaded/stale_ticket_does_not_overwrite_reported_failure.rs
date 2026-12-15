use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::option::Option::Some;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;
use crate::e::init_request::InitRequest::Started;

#[test]
fn stale_ticket_does_not_overwrite_reported_failure() {
    let registry = registry_with("m", Ram, CountingLoader::ok());
    let t0 = Instant::now();
    let ticket = match registry.request_init("m", 1, t0) {
        Started(ticket) => ticket,
        _ => panic!("expected Started"),
    };
    registry.report_failure("m", 2, "x", t0).unwrap();
    assert!(ticket.run(t0).is_err());
    assert_eq!(registry.state("m"), Some(ResourceState::Backoff));
}
