use crate::h::factory_loader::FactoryLoader;
use crate::g::kernel_register::KernelRegister;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use crate::a::memory_class::MemoryClass::Vram;

pub(crate) fn register_resource(
    registry: &ResourceRegistry<KernelRegister>,
    factory: Arc<dyn Fn() -> Result<KernelRegister, String> + Send + Sync>,
) -> Result<(), LifecycleError> {
    registry
        .register(
            RESOURCE_KEY.to_string(),
            Vram,
            Arc::new(FactoryLoader { factory }),
        )
}

pub(crate) const RESOURCE_KEY: &str = "kernel_register";

#[cfg(test)]
#[path = "test/register_resource.rs"]
mod tests;
