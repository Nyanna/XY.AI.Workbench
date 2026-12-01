#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::load::load;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::time::Instant;

#[test]
fn disabled_resource_is_unavailable_and_keeps_state() {
    let registry = registry_with("m", MemoryClass::Ram, CountingLoader::ok());
    let now = Instant::now();
    load(&registry, "m", now);
    registry.set_enabled("m", false).unwrap();
    assert!(! registry.is_available("m"));
    assert!(registry.is_loaded("m"));
    assert!(matches!(registry.request_init("m", 1, now), InitRequest::Unavailable));
    registry.set_enabled("m", true).unwrap();
    assert!(matches!(registry.request_init("m", 1, now), InitRequest::Ready(_)));
}
