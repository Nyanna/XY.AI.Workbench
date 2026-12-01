use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::handle_launch::handleLaunch;

pub(crate) fn publish(swap: &TableSwap) -> Epoch {
    let mut table = swap.next_table();
    table.add(handleLaunch(0, 1));
    swap.publish(table).unwrap()
}
