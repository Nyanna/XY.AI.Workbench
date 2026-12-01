use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::g::impl_gpu_config_validate::impl_gpu_config_validate::tests::invalid_config::invalidConfig;
use std::default::Default;
use std::time::Duration;

#[test]
fn vram_deadline_must_be_at_least_twice_the_ram_deadline() {
    let mut cfg = GpuConfig::default();
    cfg.ram_init_deadline = Duration::from_secs(30);
    cfg.vram_init_deadline = Duration::from_secs(59);
    assert!(invalidConfig(&cfg).contains("vram_init_deadline"));
    cfg.vram_init_deadline = Duration::from_secs(60);
    assert!(cfg.validate().is_ok());
}
