use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use std::sync::atomic::Ordering::SeqCst;

impl CountingSink {
    pub(crate) fn fail_after(&self, writes: i64) {
        self.remaining.store(writes, SeqCst);
    }
}
