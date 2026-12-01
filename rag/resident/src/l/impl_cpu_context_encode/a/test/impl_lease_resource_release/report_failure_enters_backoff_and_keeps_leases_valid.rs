#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::backoff::BACKOFF;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::load::load;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::ops::Add;
use std::ops::Deref;
use std::option::Option::Some;
use std::time::Instant;

#[test]
fn report_failure_enters_backoff_and_keeps_leases_valid() {
    let registry = registry_with("m", MemoryClass::Ram, CountingLoader::ok());
    let t0 = Instant::now();
    load(&registry, "m", t0);
    let lease = match registry.request_init("m", 1, t0) {
        InitRequest::Ready(lease) => lease,
        _ => panic!("expected Ready"),
    };
    registry.report_failure("m", 1, "launch failed", t0).unwrap();
    assert_eq!(registry.state("m"), Some(ResourceState::Backoff));
    assert_eq!(** lease.handle(), 0);
    assert!(registry.is_available("m"));
    match registry.request_init("m", 2, t0) {
        InitRequest::Backoff { until } => assert_eq!(until, t0 + BACKOFF),
        _ => panic!("expected Backoff"),
    }
}
