use crate::a::gpu_event_backend::GpuEventBackend;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::mock_event_lane::MockEventLane;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::thread;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::yield_now;

impl GpuEventBackend for MockEventLane {
    fn query(&self) -> Result<bool, String> {
        if self.fail.load(SeqCst) {
            return Err("device lost".to_string());
        }
        Ok(self.done.load(SeqCst))
    }

    fn synchronize(&self) -> Result<(), String> {
        while !self.done.load(SeqCst) {
            yield_now();
        }
        Ok(())
    }
}
