use crate::f::allocator::Allocator;
use crate::a::host_root_slot::HostRootSlot;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::null_sink_segment::NullSinkSegment;
use crate::a::root_slot::RootSlot;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;

pub(crate) fn swap_for(table_alloc: Arc<Allocator>) -> TableSwap {
    TableSwap::new(
        table_alloc,
        Arc::new(NullSinkSegment) as Arc<dyn TableSink>,
        Arc::new(HostRootSlot::new()) as Arc<dyn RootSlot>,
    )
}
