#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn publish_survives_poisoned_locks() {
    let f = fixtureTable(1 << 16);
    f.sink.panic_next.store(true, Ordering::SeqCst);
    let result = std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| { f.swap.publish(f.swap.next_table()) }),
    );
    assert!(result.is_err());
    assert_eq!(f.swap.published_epoch(), 0);
    assert_eq!(f.swap.publish(f.swap.next_table()), Ok(1));
}
