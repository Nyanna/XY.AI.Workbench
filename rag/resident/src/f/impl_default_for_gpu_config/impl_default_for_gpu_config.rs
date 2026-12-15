use crate::b::arena_capacities::ArenaCapacities;
use crate::d::capability_config::CapabilityConfig;
use crate::f::impl_default_for_gpu_config::a::default_headroom::DEFAULT_HEADROOM;
use crate::a::d_type_d::DTypeD;
use crate::e::gpu_config::GpuConfig;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use std::default::Default;
use std::time::Duration;

impl Default for GpuConfig {
    fn default() -> Self {
        let lifecycle = LifecycleConfig::new(
                Duration::from_secs(60),
                Duration::from_secs(600),
                Duration::from_secs(5),
            )
            .expect("default lifecycle durations are valid");
        GpuConfig {
            arenas: ArenaCapacities::default(),
            headroom: DEFAULT_HEADROOM,
            generations: 1,
            lifecycle,
            ram_init_deadline: Duration::from_secs(30),
            vram_init_deadline: Duration::from_secs(300),
            default_dtype: DTypeD::F16,
            capability: CapabilityConfig::default(),
            worker_lanes: 2,
            lane_workspace_bytes: 0,
            upload_batch: 256,
        }
    }
}
