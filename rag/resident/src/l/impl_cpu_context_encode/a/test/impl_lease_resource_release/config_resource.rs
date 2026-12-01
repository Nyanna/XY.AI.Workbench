#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::backoff::BACKOFF;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::ram_ttl::RAM_TTL;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::vram_ttl::VRAM_TTL;

pub(crate) fn configResource() -> LifecycleConfig {
    LifecycleConfig::new(RAM_TTL, VRAM_TTL, BACKOFF).unwrap()
}
