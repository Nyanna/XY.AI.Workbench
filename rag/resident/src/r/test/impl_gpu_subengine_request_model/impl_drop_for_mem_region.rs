#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mem_region::MemRegion;
use std::ops::Drop;
use std::sync::atomic::Ordering;

impl Drop for MemRegion {
    fn drop(&mut self) {
        self.live.fetch_sub(1, Ordering::SeqCst);
    }
}
