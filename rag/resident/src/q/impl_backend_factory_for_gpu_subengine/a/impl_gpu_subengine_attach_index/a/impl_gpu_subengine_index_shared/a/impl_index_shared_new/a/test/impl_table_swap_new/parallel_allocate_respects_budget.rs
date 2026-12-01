use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::clone::Clone;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn parallel_allocate_respects_budget() {
    let arena = Arc::new(arenaSegment(4096, SegmentArenaConfig::default()));
    let handles: Vec<_> = (0..16)
        .map(|_| {
            let a = Arc::clone(&arena);
            thread::spawn(move || a.allocate(256).is_ok())
        })
        .collect();
    let ok = handles.into_iter().map(|h| h.join().unwrap()).filter(|&b| b).count();
    assert_eq!(ok, 4096 / 511 - 1);
    let b = arena.budget();
    assert!(b.live + b.headroom <= b.capacity);
}
