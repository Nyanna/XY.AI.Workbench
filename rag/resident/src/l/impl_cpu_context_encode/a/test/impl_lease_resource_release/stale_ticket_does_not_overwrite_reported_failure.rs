#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::option::Option::Some;
use std::time::Instant;

#[test]
fn stale_ticket_does_not_overwrite_reported_failure() {
    let registry = registry_with("m", MemoryClass::Ram, CountingLoader::ok());
    let t0 = Instant::now();
    let ticket = match registry.request_init("m", 1, t0) {
        InitRequest::Started(ticket) => ticket,
        _ => panic!("expected Started"),
    };
    registry.report_failure("m", 2, "x", t0).unwrap();
    assert!(ticket.run(t0).is_err());
    assert_eq!(registry.state("m"), Some(ResourceState::Backoff));
}
