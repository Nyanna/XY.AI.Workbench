#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::convert::Into;
use std::result::Result::Err;

#[test]
fn register_twice_is_rejected() {
    let registry = registry_with("m", MemoryClass::Ram, CountingLoader::ok());
    assert_eq!(
        registry.register("m".into(), MemoryClass::Vram, CountingLoader::ok()),
        Err(LifecycleError::AlreadyRegistered("m".into()))
    );
}
