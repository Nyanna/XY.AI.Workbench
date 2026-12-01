#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::a::reader_id::ReaderId;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::h::table_guard::TableGuard;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn pinned_content_matches_epoch_under_concurrent_publish_and_reclaim() {
    let f = Arc::new(fixtureTable(1 << 20));
    let stop = Arc::new(AtomicBool::new(false));
    let reader = {
        let f = Arc::clone(&f);
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            let id = f.swap.register_reader();
            let mut checked = 0u64;
            while !stop.load(Ordering::Acquire) {
                match f.swap.acquire(id) {
                    Err(TableSwapError::NoTable) => thread::yield_now(),
                    Err(e) => panic!("unexpected error: {e}"),
                    Ok(guard) => {
                        let bytes = f
                            .sink
                            .bytes_at(guard.root())
                            .expect("root must point at a written table");
                        let decoded = SegmentTable::decode(&bytes).unwrap();
                        assert_eq!(& decoded, guard.table());
                        checked += 1;
                    }
                }
            }
            checked
        })
    };
    for _ in 0..300 {
        let mut table = f.swap.next_table();
        table.add(segTable(table.epoch()));
        f.swap.publish(table).unwrap();
        f.swap.reclaim(u64::MAX);
    }
    stop.store(true, Ordering::Release);
    assert!(reader.join().unwrap() > 0);
}
