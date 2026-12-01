#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::option::Option::Some;
use std::time::Instant;

#[test]
fn disabled_uninitialized_does_not_change_state() {
    let registry = registry_with("m", MemoryClass::Ram, CountingLoader::ok());
    registry.set_enabled("m", false).unwrap();
    assert!(
        matches!(registry.request_init("m", 1, Instant::now()), InitRequest::Unavailable)
    );
    assert_eq!(registry.state("m"), Some(ResourceState::Uninitialized));
}
