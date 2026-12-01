use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::a::lifecycle_config::LifecycleConfig;
#[cfg(test)]
use crate::g::impl_gpu_config_validate::impl_gpu_config_validate::tests::invalid_config::invalidConfig;
#[cfg(test)]
use crate::g::impl_gpu_config_validate::impl_gpu_config_validate::tests::lifecycle_config_fn::lifecycleConfig;
use std::default::Default;

#[test]
fn vram_ttl_must_be_at_least_twice_the_ram_ttl() {
    let mut cfg = GpuConfig::default();
    cfg.lifecycle = lifecycleConfig(60, 119);
    assert!(invalidConfig(&cfg).contains("vram_ttl"));
    cfg.lifecycle = lifecycleConfig(60, 120);
    assert!(cfg.validate().is_ok());
}
