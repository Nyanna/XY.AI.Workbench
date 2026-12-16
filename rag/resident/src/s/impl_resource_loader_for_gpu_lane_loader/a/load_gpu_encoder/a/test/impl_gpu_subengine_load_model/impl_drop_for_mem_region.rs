use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mem_region::MemRegion;
use std::ops::Drop;
use std::sync::atomic::Ordering::SeqCst;

impl Drop for MemRegion {
    fn drop(&mut self) {
        self.live.fetch_sub(1, SeqCst);
    }
}
