#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_n::publish_n;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn parallel_reclaim_frees_each_entry_once() {
    let f = Arc::new(fixtureTable(1 << 20));
    publish_n(&f, 21);
    assert_eq!(f.swap.retired_count(), 20);
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let f = Arc::clone(&f);
            thread::spawn(move || f.swap.reclaim(u64::MAX))
        })
        .collect();
    let total: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert_eq!(total, 20);
    assert_eq!(f.swap.retired_count(), 0);
}
