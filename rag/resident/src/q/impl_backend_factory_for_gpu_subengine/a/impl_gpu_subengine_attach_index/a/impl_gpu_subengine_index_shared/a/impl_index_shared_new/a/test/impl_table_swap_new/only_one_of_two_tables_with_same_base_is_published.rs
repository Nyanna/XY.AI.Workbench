#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_n::publish_n;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn only_one_of_two_tables_with_same_base_is_published() {
    let f = fixtureTable(1 << 16);
    publish_n(&f, 1);
    let mut a = f.swap.next_table();
    let mut b = f.swap.next_table();
    a.add(segTable(1000));
    b.add(segTable(2000));
    assert_eq!(f.swap.publish(a), Ok(2));
    let retired = f.swap.retired_count();
    let root = f.swap.root_value();
    assert_eq!(
        f.swap.publish(b), Err(TableSwapError::StaleMapping { expected : 3, got : 2 })
    );
    assert_eq!(f.swap.published_epoch(), 2);
    assert_eq!(f.swap.retired_count(), retired);
    assert_eq!(f.swap.root_value(), root);
}
