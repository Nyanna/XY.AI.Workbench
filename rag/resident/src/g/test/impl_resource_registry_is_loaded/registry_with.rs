#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::config_resource::configResource;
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
