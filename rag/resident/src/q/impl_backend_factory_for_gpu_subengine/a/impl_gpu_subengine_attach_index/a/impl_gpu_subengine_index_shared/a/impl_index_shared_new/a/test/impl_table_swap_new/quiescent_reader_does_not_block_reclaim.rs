#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::a::reader_id::ReaderId;
use crate::h::table_guard::TableGuard;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_n::publish_n;
use std::mem::drop;

#[test]
fn quiescent_reader_does_not_block_reclaim() {
    let f = fixtureTable(1 << 16);
    let id = f.swap.register_reader();
    publish_n(&f, 1);
    let guard = f.swap.acquire(id).unwrap();
    publish_n(&f, 1);
    drop(guard);
    f.swap.set_quiescent(id, true).unwrap();
    assert_eq!(f.swap.reclaim(u64::MAX), 1);
}
