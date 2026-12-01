#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::backoff::BACKOFF;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::ram_ttl::RAM_TTL;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::vram_ttl::VRAM_TTL;
use std::result::Result::Err;

#[test]
fn config_requires_vram_ttl_longer_than_ram_ttl() {
    assert_eq!(
        LifecycleConfig::new(RAM_TTL, RAM_TTL, BACKOFF),
        Err(LifecycleError::InvalidConfig)
    );
    assert_eq!(
        LifecycleConfig::new(VRAM_TTL, RAM_TTL, BACKOFF),
        Err(LifecycleError::InvalidConfig)
    );
    assert!(LifecycleConfig::new(RAM_TTL, VRAM_TTL, BACKOFF).is_ok());
}
