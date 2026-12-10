#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use std::sync::Condvar;
use std::sync::Mutex;

impl GateLane {
    pub(crate) fn new() -> Self {
        GateLane {
            open: Mutex::new(false),
            cv: Condvar::new(),
        }
    }
}
