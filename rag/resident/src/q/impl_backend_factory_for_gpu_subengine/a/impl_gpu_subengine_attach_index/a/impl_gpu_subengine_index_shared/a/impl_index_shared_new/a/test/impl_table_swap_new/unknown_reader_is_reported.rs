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
use std::result::Result::Err;

#[test]
fn unknown_reader_is_reported() {
    let f = fixtureTable(1 << 16);
    publish_n(&f, 1);
    let ghost = ReaderId(4242);
    assert_eq!(f.swap.report_epoch(ghost, 1), Err(TableSwapError::UnknownReader(ghost)));
    assert_eq!(
        f.swap.set_quiescent(ghost, true), Err(TableSwapError::UnknownReader(ghost))
    );
    assert_eq!(f.swap.reader_epoch(ghost), Err(TableSwapError::UnknownReader(ghost)));
    assert_eq!(
        f.swap.unregister_reader(ghost), Err(TableSwapError::UnknownReader(ghost))
    );
    assert!(matches!(f.swap.acquire(ghost), Err(TableSwapError::UnknownReader(_))));
}
