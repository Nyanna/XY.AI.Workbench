#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use std::ops::DerefMut;

impl GateLane {
    pub(crate) fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.cv.notify_all();
    }
}
