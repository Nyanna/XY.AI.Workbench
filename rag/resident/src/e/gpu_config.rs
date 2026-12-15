use crate::b::arena_capacities::ArenaCapacities;
use crate::d::capability_config::CapabilityConfig;
use crate::a::d_type_d::DTypeD;
use crate::a::lifecycle_config::LifecycleConfig;
use std::clone::Clone;
use std::time::Duration;

#[derive(Clone, Debug)]
pub(crate) struct GpuConfig {
    pub(crate) arenas: ArenaCapacities,
    pub(crate) headroom: u64,
    pub(crate) generations: u32,
    pub(crate) lifecycle: LifecycleConfig,
    pub(crate) ram_init_deadline: Duration,
    pub(crate) vram_init_deadline: Duration,
    pub(crate) default_dtype: DTypeD,
    pub(crate) capability: CapabilityConfig,
    pub(crate) worker_lanes: usize,
    pub(crate) lane_workspace_bytes: usize,
    pub(crate) upload_batch: usize,
}
