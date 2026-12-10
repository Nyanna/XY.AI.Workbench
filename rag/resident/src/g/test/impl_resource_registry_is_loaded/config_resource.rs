#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::backoff::BACKOFF;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::ram_ttl::RAM_TTL;
#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::vram_ttl::VRAM_TTL;

pub(crate) fn configResource() -> LifecycleConfig {
    LifecycleConfig::new(RAM_TTL, VRAM_TTL, BACKOFF).unwrap()
}
