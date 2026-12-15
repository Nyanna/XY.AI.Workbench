use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn publish_survives_poisoned_locks() {
    let f = fixtureTable(1 << 16);
    f.sink.panic_next.store(true, SeqCst);
    let result = catch_unwind(
        AssertUnwindSafe(|| { f.swap.publish(f.swap.next_table()) }),
    );
    assert!(result.is_err());
    assert_eq!(f.swap.published_epoch(), 0);
    assert_eq!(f.swap.publish(f.swap.next_table()), Ok(1));
}
