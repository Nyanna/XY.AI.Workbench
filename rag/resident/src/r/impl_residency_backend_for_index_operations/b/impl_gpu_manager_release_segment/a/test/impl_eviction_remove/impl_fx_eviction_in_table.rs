use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;

impl FxEviction {
    pub(crate) fn in_table(&self, region: &RegionHandle) -> bool {
        self.swap.current_table().is_some_and(|t| t.segments().contains(region))
    }
}
