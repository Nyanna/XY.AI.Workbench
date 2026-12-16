use std::sync::atomic::Ordering::SeqCst;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::mem_region::MemRegion;
use std::ops::Drop;

impl Drop for MemRegion {
    fn drop(&mut self) {
        self.live.fetch_sub(1, SeqCst);
    }
}
