use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_budget::ArenaBudget;
use crate::d::event::Event;
use crate::e::readers::Readers;
use crate::b::region_handle::RegionHandle;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::e::state_segment::StateSegment;
use crate::e::map_allocator_error::map_allocator_error;
use crate::e::readers::Readers::After;
use crate::e::readers::Readers::None;
use crate::d::segment_arena_error::SegmentArenaError::ReplacementInProgress;
use crate::d::segment_arena_error::SegmentArenaError::StaleRegion;
use log::debug;
use std::borrow::Borrow;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn release(
        &self,
        seg: &Segment,
        readers: Readers,
    ) -> Result<(), SegmentArenaError> {
        let mut st = self.lock();
        let region = seg.region;
        if !st.live.contains_key(&region) || !self.alloc().is_live(&region) {
            return Err(StaleRegion);
        }
        if let Some(r) = &st.replacement {
            if r.old.region == region || r.new.region == region {
                return Err(ReplacementInProgress);
            }
        }
        let result = match readers {
            None => self.alloc().free(&region),
            After(ev) => self.alloc().free_deferred(&region, ev),
        };
        result.map_err(|e| map_allocator_error(e, region.len()))?;
        st.live.remove(&region);
        debug!("segment released: {}", self.budget_locked(& st));
        Ok(())
    }
}
