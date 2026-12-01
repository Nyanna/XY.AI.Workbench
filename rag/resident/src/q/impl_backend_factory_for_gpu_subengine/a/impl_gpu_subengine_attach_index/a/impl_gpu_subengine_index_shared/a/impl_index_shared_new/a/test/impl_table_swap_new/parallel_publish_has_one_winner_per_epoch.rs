#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn parallel_publish_has_one_winner_per_epoch() {
    let f = Arc::new(fixtureTable(1 << 20));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let f = Arc::clone(&f);
            thread::spawn(move || {
                let mut wins = 0u64;
                for _ in 0..25 {
                    let mut table = f.swap.next_table();
                    table.add(segTable(table.epoch()));
                    match f.swap.publish(table) {
                        Ok(_) => wins += 1,
                        Err(TableSwapError::StaleMapping { .. }) => {}
                        Err(e) => panic!("unexpected error: {e}"),
                    }
                }
                wins
            })
        })
        .collect();
    let wins: u64 = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert!(wins > 0);
    assert_eq!(f.swap.published_epoch(), wins);
    assert_eq!(f.swap.retired_count() as u64, wins - 1);
    assert_eq!(f.swap.current_table().unwrap().len() as u64, wins);
}
