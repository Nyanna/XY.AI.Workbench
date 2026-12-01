use crate::f::allocator::Allocator;
use crate::d::bump_segment::BumpSegment;
use crate::e::readers::Readers;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn bump_segment_claims() {
    let arena = arenaSegment(8192, SegmentArenaConfig::default());
    let mut b = arena.allocate_bump(256).unwrap();
    let base = b.segment().offset;
    assert_eq!(b.claim(3, 1).unwrap(), base);
    assert_eq!(b.claim(4, 8).unwrap(), base + 8);
    assert_eq!(b.written(), 12);
    assert_eq!(b.written() + b.remaining(), 256);
    assert_eq!(b.claim(0, 16).unwrap(), base + 16);
    assert_eq!(b.claim(1, 3), Err(SegmentArenaError::InvalidAlignment));
    assert_eq!(b.claim(1, 0), Err(SegmentArenaError::InvalidAlignment));
    let rem = b.remaining();
    assert_eq!(
        b.claim(rem + 1, 1), Err(SegmentArenaError::Exhausted { requested : rem + 1,
        available : rem })
    );
    assert_eq!(b.remaining(), rem);
    assert_eq!(
        b.claim(u64::MAX, 1).unwrap_err(), SegmentArenaError::Exhausted { requested :
        u64::MAX, available : rem }
    );
    let (seg, written) = b.into_parts();
    assert_eq!(written, 16);
    arena.release(&seg, Readers::None).unwrap();
}
