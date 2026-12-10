use crate::b::event_error::EventError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::run_log::RunLog;
use std::collections::HashSet;
use std::result::Result;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;
use std::vec::Vec;

pub(crate) struct TestRunner {
    pub(crate) launch: Launch,
    pub(crate) gated: HashSet<u32>,
    pub(crate) gate: GateLane,
    pub(crate) entered: AtomicUsize,
    pub(crate) sleep: Vec<(LaneKind, Duration)>,
    pub(crate) panic_run: bool,
    pub(crate) panic_collect: bool,
    pub(crate) runs: Mutex<Vec<RunLog>>,
    pub(crate) collects: Mutex<Vec<(Vec<u32>, Result<(), EventError>)>>,
}
