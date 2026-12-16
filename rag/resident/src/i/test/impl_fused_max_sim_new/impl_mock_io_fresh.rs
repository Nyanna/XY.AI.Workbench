use crate::i::impl_fused_max_sim_new::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use crate::i::impl_fused_max_sim_new::tests::region_max::regionMax;
use std::sync::atomic::Ordering;

impl MockIo {
    pub(crate) fn fresh(&self) -> RegionHandle {
        regionMax(self.next.fetch_add(1, Ordering::SeqCst) as u64 + 20, 16)
    }
}
