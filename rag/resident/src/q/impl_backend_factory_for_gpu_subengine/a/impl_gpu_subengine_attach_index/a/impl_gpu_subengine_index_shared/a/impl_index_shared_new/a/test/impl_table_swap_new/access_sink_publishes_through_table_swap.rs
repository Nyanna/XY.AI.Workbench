use crate::f::access_sink::AccessSink;
use crate::f::allocator::Allocator;
use crate::d::event::Event;
use crate::a::host_root_slot::HostRootSlot;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::vec_backend::VecBackend;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::access_sink_fn::access_sink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::backend_table::backendTable;
use crate::a::lock::lock;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::make_allocator_table::make_allocatorTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::boxed::Box;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Arc;

#[test]
fn access_sink_publishes_through_table_swap() {
    let store = backendTable(4096);
    let sink = access_sink(&store, Box::new(|| Ok(None)));
    let swap = TableSwap::new(
        make_allocatorTable(4096),
        Arc::new(sink),
        Arc::new(HostRootSlot::new()),
    );
    let mut table = swap.next_table();
    table.add(segTable(0));
    swap.publish(table.clone()).unwrap();
    let bytes = lock(&store.data)[..table.encoded_len()].to_vec();
    assert_eq!(SegmentTable::decode(& bytes).unwrap(), table);
}
