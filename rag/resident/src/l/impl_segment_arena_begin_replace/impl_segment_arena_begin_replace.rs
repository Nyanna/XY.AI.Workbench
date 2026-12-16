use crate::d::segment_arena_error::SegmentArenaError::Exhausted;
use crate::d::segment_arena_error::SegmentArenaError::ReplacementInProgress;
use crate::d::segment_arena_error::SegmentArenaError::StaleRegion;
use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::b::region_handle::RegionHandle;
use crate::a::replacement_budget::ReplacementBudget;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::e::state_segment::StateSegment;
use log::debug;
use std::borrow::Borrow;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn begin_replace(&self, old: &Segment) -> Result<Segment, SegmentArenaError> {
        let mut st = self.lock();
        if st.replacement.is_some() {
            return Err(ReplacementInProgress);
        }
        self.alloc().reap();
        let tracked = match st.live.get(&old.region) {
            Some(s) if self.alloc().is_live(&old.region) => *s,
            _ => return Err(StaleRegion),
        };
        let size = tracked.region.len();
        let occupied = self.occupied();
        let need = ReplacementBudget {
            live_bytes: occupied,
            replacements: self.config.concurrent_replacements,
            largest_segment: st.largest(),
        }
            .swap_need(size);
        let fits = need
            .and_then(|n| n.checked_add(self.reserve))
            .is_some_and(|n| n <= self.capacity);
        if !fits {
            return Err(Exhausted {
                requested: size,
                available: self
                    .capacity
                    .saturating_sub(occupied)
                    .saturating_sub(self.reserve),
            });
        }
        let new = self.place(size, tracked.len)?;
        st.live.insert(new.region, new);
        st.replacement = Some(ReplacementInfo {
            old: tracked,
            new,
        });
        debug!("replacement started: {}", self.budget_locked(& st));
        Ok(new)
    }
}
