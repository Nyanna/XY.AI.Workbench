use crate::f::allocator::Allocator;
use crate::a::host_root_slot::HostRootSlot;
use crate::a::root_sentinel::ROOT_SENTINEL;
use crate::b::region_handle::RegionHandle;
use crate::a::root_slot::RootSlot;
use crate::a::segment_bytes_table::SEGMENT_BYTESTable;
use crate::c::segment_table::SegmentTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::shared_memory_sink::SharedMemorySink;
use crate::a::table_header_bytes::TABLE_HEADER_BYTES;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::make_allocator_table::make_allocatorTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;

#[test]
    #[ignore]
    fn every_observed_root_points_at_a_complete_table() {
        const ARENA_BYTES: u64 = 8 << 20;
        let words: Arc<Vec<AtomicU64>> = Arc::new(
            (0..ARENA_BYTES / 8).map(|_| AtomicU64::new(0)).collect(),
        );
        let root = Arc::new(HostRootSlot::new());
        let swap = Arc::new(
            TableSwap::new(
                make_allocatorTable(ARENA_BYTES),
                Arc::new(SharedMemorySink {
                    words: Arc::clone(&words),
                }),
                Arc::clone(&root) as Arc<dyn RootSlot>,
            ),
        );
        let stop = Arc::new(AtomicBool::new(false));
        let reader = {
            let words = Arc::clone(&words);
            let root = Arc::clone(&root);
            let stop = Arc::clone(&stop);
            thread::spawn(move || {
                let mut last_epoch = 0u64;
                let mut observed = 0u64;
                while !stop.load(Ordering::Acquire) {
                    let offset = root.load_acquire();
                    if offset == ROOT_SENTINEL {
                        continue;
                    }
                    let base = (offset / 8) as usize;
                    let count = (words[base + 1].load(Ordering::Relaxed) & 0xffff_ffff)
                        as usize;
                    let total_words = (TABLE_HEADER_BYTES + SEGMENT_BYTESTable * count) / 8;
                    let mut bytes = Vec::with_capacity(total_words * 8);
                    for w in &words[base..base + total_words] {
                        bytes
                            .extend_from_slice(&w.load(Ordering::Relaxed).to_le_bytes());
                    }
                    let table = SegmentTable::decode(&bytes).expect("complete table");
                    assert_eq!(table.len() as u64, table.epoch());
                    assert!(table.epoch() >= last_epoch);
                    last_epoch = table.epoch();
                    observed += 1;
                }
                observed
            })
        };
        for _ in 0..300 {
            let mut table = swap.next_table();
            table.add(segTable(table.epoch()));
            swap.publish(table).unwrap();
        }
        stop.store(true, Ordering::Release);
        assert!(reader.join().unwrap() > 0);
    }
