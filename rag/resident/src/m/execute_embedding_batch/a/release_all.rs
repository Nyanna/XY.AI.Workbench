use crate::f::allocator::Allocator;
use crate::e::readers::Readers;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use log::warn;
use std::borrow::Borrow;
use std::result::Result::Err;
use crate::e::readers::Readers::None;

pub(crate) fn release_all<A: Borrow<Allocator>>(arena: &SegmentArena<A>, segments: &[Segment]) {
    for seg in segments {
        if let Err(e) = arena.release(seg, None) {
            warn!("releasing embedding batch segment failed: {e}");
        }
    }
}
