use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::flag_sink::FlagSink;
use crate::a::host_root_slot::HostRootSlot;
use crate::a::root_slot::RootSlot;
use crate::h::table_publisher::TablePublisher;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::make_allocator_consistency::make_allocatorConsistency;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub(crate) fn publisher() -> (TablePublisher, Arc<TableSwap>, Arc<FlagSink>) {
    let sink = Arc::new(FlagSink {
        fail: AtomicBool::new(false),
    });
    let swap = Arc::new(
        TableSwap::new(
            make_allocatorConsistency(1 << 20),
            Arc::clone(&sink) as Arc<dyn TableSink>,
            Arc::new(HostRootSlot::new()) as Arc<dyn RootSlot>,
        ),
    );
    (TablePublisher::new(Arc::clone(&swap)), swap, sink)
}
