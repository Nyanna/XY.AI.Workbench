#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn register_starts_uninitialized_and_loads_nothing() {
    let loader = CountingLoader::ok();
    let registry = registry_with("m", MemoryClass::Ram, loader.clone());
    assert_eq!(registry.state("m"), Some(ResourceState::Uninitialized));
    assert!(registry.is_available("m"));
    assert!(! registry.is_loaded("m"));
    assert_eq!(loader.calls(), 0);
    assert_eq!(registry.state("other"), None);
}
