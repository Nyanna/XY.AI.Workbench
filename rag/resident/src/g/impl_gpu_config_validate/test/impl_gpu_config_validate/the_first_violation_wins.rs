use crate::a::d_type::DType;
use crate::e::gpu_config::GpuConfig;
use crate::a::lifecycle_config::LifecycleConfig;
#[cfg(test)]
use crate::g::impl_gpu_config_validate::impl_gpu_config_validate::tests::invalid_config::invalidConfig;
#[cfg(test)]
use crate::g::impl_gpu_config_validate::impl_gpu_config_validate::tests::lifecycle_config_fn::lifecycleConfig;
use std::default::Default;
use std::time::Duration;

#[test]
fn the_first_violation_wins() {
    let mut cfg = GpuConfig::default();
    cfg.default_dtype = DType::BF16;
    cfg.worker_lanes = 0;
    cfg.upload_batch = 0;
    cfg.lifecycle = lifecycleConfig(60, 61);
    cfg.vram_init_deadline = Duration::from_secs(1);
    assert!(invalidConfig(&cfg).contains("dtype"));
    cfg.default_dtype = DType::F16;
    assert!(invalidConfig(&cfg).contains("worker_lanes"));
    cfg.worker_lanes = 1;
    assert!(invalidConfig(&cfg).contains("upload_batch"));
    cfg.upload_batch = 1;
    assert!(invalidConfig(&cfg).contains("vram_ttl"));
    cfg.lifecycle = lifecycleConfig(60, 600);
    assert!(invalidConfig(&cfg).contains("vram_init_deadline"));
}
