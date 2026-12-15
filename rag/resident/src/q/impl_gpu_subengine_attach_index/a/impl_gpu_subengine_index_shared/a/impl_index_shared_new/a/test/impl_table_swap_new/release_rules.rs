use crate::f::allocator::Allocator;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::e::readers::Readers;
use crate::a::replacement_budget::ReplacementBudget;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::result::Result::Err;
use crate::e::readers::Readers::After;
use crate::e::readers::Readers::None;

#[test]
fn release_rules() {
    let arena = arenaSegment(8192, SegmentArenaConfig::default());
    let s = arena.allocate(256).unwrap();
    arena.release(&s, None).unwrap();
    assert_eq!(arena.release(& s, Readers::None), Err(SegmentArenaError::StaleRegion));
    let s = arena.allocate(256).unwrap();
    let (ev, ctl) = Event::mock();
    arena.release(&s, After(ev)).unwrap();
    assert_eq!(arena.stats().live_segments, 0);
    assert_eq!(arena.replacement_budget().live_bytes, 511);
    ctl.complete();
    arena.allocate(256).unwrap();
    assert_eq!(arena.replacement_budget().live_bytes, 511);
}
