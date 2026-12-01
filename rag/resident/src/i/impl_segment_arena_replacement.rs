use crate::f::allocator::Allocator;
use crate::d::replacement_info::ReplacementInfo;
use crate::g::segment_arena::SegmentArena;
use crate::e::state_segment::StateSegment;
use std::borrow::Borrow;
use std::option::Option;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn replacement(&self) -> Option<ReplacementInfo> {
        self.lock().replacement
    }
}
