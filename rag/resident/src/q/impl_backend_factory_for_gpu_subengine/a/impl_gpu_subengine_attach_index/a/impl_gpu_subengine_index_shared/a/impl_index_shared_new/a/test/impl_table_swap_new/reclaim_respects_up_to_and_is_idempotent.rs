use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::b::region_handle::RegionHandle;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_n::publish_n;
use std::ops::Index;

#[test]
fn reclaim_respects_up_to_and_is_idempotent() {
    let f = fixtureTable(1 << 16);
    publish_n(&f, 3);
    let regions = f.sink.regions();
    assert_eq!(f.swap.retired_count(), 2);
    assert_eq!(f.swap.reclaim(1), 0);
    assert_eq!(f.swap.reclaim(2), 1);
    assert_eq!(f.swap.reclaim(2), 0);
    assert!(! f.alloc.is_live(& regions[0]));
    assert!(f.alloc.is_live(& regions[1]));
    assert_eq!(f.swap.reclaim(u64::MAX), 1);
    assert_eq!(f.swap.reclaim(u64::MAX), 0);
    assert_eq!(f.swap.retired_count(), 0);
    assert!(! f.alloc.is_live(& regions[1]));
    assert!(f.alloc.is_live(& regions[2]));
}
