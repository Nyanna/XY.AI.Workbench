use crate::a::arena_kind::ArenaKind;
use crate::a::compute_capability::ComputeCapability;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mem_region::MemRegion;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::priority::Priority;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::device_fixture::deviceFixture;
use std::collections::HashMap;
use std::collections::HashSet;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl MockBackendFixture {
    pub(crate) fn new(ordinals: &[u32]) -> Arc<MockBackendFixture> {
        Arc::new(MockBackendFixture {
            devices: Mutex::new(ordinals.iter().map(|o| deviceFixture(*o)).collect()),
            fail_devices: AtomicBool::new(false),
            retained: Mutex::new(Vec::new()),
            fail_retain: Mutex::new(HashSet::new()),
            no_context: Mutex::new(HashSet::new()),
            compute_capability: Mutex::new(ComputeCapability {
                major: 7,
                minor: 5,
            }),
            streams: Mutex::new(Vec::new()),
            streams_before_failure: AtomicUsize::new(usize::MAX),
            free: Arc::new(AtomicU64::new(64 * MIBFixture)),
            reserved: Mutex::new(Vec::new()),
            fail_reserve: Mutex::new(None),
            shrink: Mutex::new(None),
            live: Arc::new(AtomicUsize::new(0)),
            tables: Mutex::new(Vec::new()),
            visible_writes: AtomicUsize::new(0),
            memory: Mutex::new(HashMap::new()),
        })
    }
}
