use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::option::Option::Some;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;

#[test]
fn disabled_uninitialized_does_not_change_state() {
    let registry = registry_with("m", Ram, CountingLoader::ok());
    registry.set_enabled("m", false).unwrap();
    assert!(
        matches!(registry.request_init("m", 1, Instant::now()), InitRequest::Unavailable)
    );
    assert_eq!(registry.state("m"), Some(ResourceState::Uninitialized));
}
