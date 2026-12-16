use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use crate::a::memory_class::MemoryClass::Ram;
use std::convert::Into;
use std::result::Result::Err;

#[test]
fn register_twice_is_rejected() {
    let registry = registry_with("m", Ram, CountingLoader::ok());
    assert_eq!(
        registry.register("m".into(), MemoryClass::Vram, CountingLoader::ok()),
        Err(LifecycleError::AlreadyRegistered("m".into()))
    );
}
