#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;

impl FxEviction {
    pub(crate) fn in_table(&self, region: &RegionHandle) -> bool {
        self.swap.current_table().is_some_and(|t| t.segments().contains(region))
    }
}
