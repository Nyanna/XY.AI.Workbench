use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::g::table_swap::TableSwap;

impl FxEviction {
    pub(crate) fn reclaim_all(&self) -> usize {
        self.ev.reclaim(self.swap.min_reader_epoch())
    }
}
