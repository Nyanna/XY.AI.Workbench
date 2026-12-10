use crate::a::arena_kind::ArenaKind;
use crate::a::compute_capability::ComputeCapability;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mem_region::MemRegion;
use crate::a::priority::Priority;
use std::collections::HashMap;
use std::collections::HashSet;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::Weak;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

/// Backend over host memory that records every call.
pub(crate) struct MockBackendFixture {
    pub(crate) devices: Mutex<Vec<GpuDeviceInfo>>,
    pub(crate) fail_devices: AtomicBool,
    pub(crate) retained: Mutex<Vec<u32>>,
    pub(crate) fail_retain: Mutex<HashSet<u32>>,
    pub(crate) no_context: Mutex<HashSet<u32>>,
    pub(crate) compute_capability: Mutex<ComputeCapability>,
    pub(crate) streams: Mutex<Vec<(u32, Priority)>>,
    pub(crate) streams_before_failure: AtomicUsize,
    pub(crate) free: Arc<AtomicU64>,
    pub(crate) reserved: Mutex<Vec<(u32, ArenaKind)>>,
    pub(crate) fail_reserve: Mutex<Option<ArenaKind>>,
    /// The named arena gets a region of 16 bytes only.
    pub(crate) shrink: Mutex<Option<ArenaKind>>,
    pub(crate) live: Arc<AtomicUsize>,
    pub(crate) tables: Mutex<Vec<Vec<u8>>>,
    pub(crate) visible_writes: AtomicUsize,
    pub(crate) memory: Mutex<HashMap<(u32, ArenaKind), Weak<MemRegion>>>,
}
