#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::config_resource::configResource;
use std::string::ToString;
use std::sync::Arc;

pub(crate) fn registry_with(
    key: &str,
    class: MemoryClass,
    loader: Arc<CountingLoader>,
) -> ResourceRegistry<u32> {
    let registry = ResourceRegistry::new(configResource());
    registry.register(key.to_string(), class, loader).unwrap();
    registry
}
