use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::g::impl_gpu_config_validate::impl_gpu_config_validate::tests::invalid_config::invalidConfig;
use std::default::Default;

#[test]
fn lanes_and_batches_must_be_positive() {
    let mut cfg = GpuConfig::default();
    cfg.worker_lanes = 0;
    assert!(invalidConfig(&cfg).contains("worker_lanes"));
    cfg.worker_lanes = 1;
    assert!(cfg.validate().is_ok());
    cfg.upload_batch = 0;
    assert!(invalidConfig(&cfg).contains("upload_batch"));
    cfg.upload_batch = 1;
    assert!(cfg.validate().is_ok());
}
