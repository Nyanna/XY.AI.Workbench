use crate::b::arena_capacities::ArenaCapacities;
use crate::f::impl_default_for_gpu_config::a::default_headroom::DEFAULT_HEADROOM;
use crate::a::d_type_d::DTypeD;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::a::lifecycle_config::LifecycleConfig;
use std::default::Default;
use std::time::Duration;

#[test]
fn defaults_are_valid_and_fp16_first() {
    let cfg = GpuConfig::default();
    assert!(cfg.validate().is_ok());
    assert_eq!(cfg.default_dtype, DTypeD::F16);
    assert_eq!(cfg.headroom, DEFAULT_HEADROOM);
    assert_eq!(cfg.generations, 1);
    assert_eq!(cfg.worker_lanes, 2);
    assert_eq!(cfg.upload_batch, 256);
    assert_eq!(cfg.lane_workspace_bytes, 0);
    assert_eq!(cfg.lifecycle.ram_ttl(), Duration::from_secs(60));
    assert_eq!(cfg.lifecycle.vram_ttl(), Duration::from_secs(600));
    assert_eq!(cfg.lifecycle.backoff(), Duration::from_secs(5));
    assert_eq!(cfg.ram_init_deadline, Duration::from_secs(30));
    assert_eq!(cfg.vram_init_deadline, Duration::from_secs(300));
    assert_eq!(cfg.arenas, ArenaCapacities::default());
}
