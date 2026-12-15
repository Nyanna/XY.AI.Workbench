use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::option::Option::Some;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;

#[test]
fn report_failure_from_uninitialized_is_allowed() {
    let registry = registry_with("m", Ram, CountingLoader::ok());
    let t0 = Instant::now();
    registry.report_failure("m", 1, "x", t0).unwrap();
    assert_eq!(registry.state("m"), Some(ResourceState::Backoff));
}
