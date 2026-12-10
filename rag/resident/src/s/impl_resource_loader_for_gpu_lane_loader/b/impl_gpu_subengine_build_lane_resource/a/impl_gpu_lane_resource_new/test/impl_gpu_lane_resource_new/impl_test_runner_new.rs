use crate::b::event_error::EventError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::run_log::RunLog;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

impl TestRunner {
    pub(crate) fn new(launch: Launch) -> Self {
        TestRunner {
            launch,
            gated: HashSet::new(),
            gate: GateLane::new(),
            entered: AtomicUsize::new(0),
            sleep: Vec::new(),
            panic_run: false,
            panic_collect: false,
            runs: Mutex::new(Vec::new()),
            collects: Mutex::new(Vec::new()),
        }
    }
}
