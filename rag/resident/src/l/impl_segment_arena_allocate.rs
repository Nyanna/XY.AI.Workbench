use crate::d::segment_arena_error::SegmentArenaError::Exhausted;
use crate::d::segment_arena_error::SegmentArenaError::ZeroLength;
use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::e::state_segment::StateSegment;
use crate::a::align_up_segment::align_upSegment;
use log::debug;
use std::borrow::Borrow;
use std::cmp::Ord;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn allocate(&self, len: u64) -> Result<Segment, SegmentArenaError> {
        if len == 0 {
            return Err(ZeroLength);
        }
        let mut st = self.lock();
        self.alloc().reap();
        self.prune_freed(&mut st);
        let occupied = self.occupied();
        let alignment = self.config.alignment;
        let sizes = align_upSegment(len, alignment)
            .and_then(|l| l.checked_add(alignment - 1).map(|a| (l, a)));
        let Some((seg_len, region_len)) = sizes else {
            return Err(Exhausted {
                requested: len,
                available: self
                    .capacity
                    .saturating_sub(occupied)
                    .saturating_sub(self.reserve)
                    .saturating_sub(self.headroom_for(st.largest())),
            });
        };
        let headroom = self.headroom_for(st.largest().max(region_len));
        let fits = occupied
            .checked_add(region_len)
            .and_then(|v| v.checked_add(headroom))
            .and_then(|v| v.checked_add(self.reserve))
            .is_some_and(|v| v <= self.capacity);
        if !fits {
            return Err(Exhausted {
                requested: region_len,
                available: self
                    .capacity
                    .saturating_sub(occupied)
                    .saturating_sub(self.reserve)
                    .saturating_sub(headroom),
            });
        }
        let seg = self.place(region_len, seg_len)?;
        st.live.insert(seg.region, seg);
        debug!("segment allocated: {}", self.budget_locked(& st));
        Ok(seg)
    }
}
