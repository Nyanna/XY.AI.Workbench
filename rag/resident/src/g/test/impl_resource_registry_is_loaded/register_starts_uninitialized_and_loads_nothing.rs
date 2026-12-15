use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::memory_class::MemoryClass::Ram;

#[test]
fn register_starts_uninitialized_and_loads_nothing() {
    let loader = CountingLoader::ok();
    let registry = registry_with("m", Ram, loader.clone());
    assert_eq!(registry.state("m"), Some(ResourceState::Uninitialized));
    assert!(registry.is_available("m"));
    assert!(! registry.is_loaded("m"));
    assert_eq!(loader.calls(), 0);
    assert_eq!(registry.state("other"), None);
}
