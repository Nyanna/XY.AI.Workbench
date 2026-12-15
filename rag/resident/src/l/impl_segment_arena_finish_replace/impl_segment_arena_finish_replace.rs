use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::c::deferred_segment::DeferredSegment;
use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::c::segment_table::SegmentTable;
use crate::e::state_segment::StateSegment;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use log::debug;
use std::borrow::Borrow;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::d::segment_arena_error::SegmentArenaError::NoReplacement;
use crate::d::segment_arena_error::SegmentArenaError::OldNotInTable;
use crate::d::segment_arena_error::SegmentArenaError::Publish;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn finish_replace(&self, swap: &TableSwap) -> Result<Epoch, SegmentArenaError> {
        let mut st = self.lock();
        let info = st.replacement.ok_or(NoReplacement)?;
        let mut table = swap.next_table();
        if !table.replace(&info.old.region, info.new.region) {
            return Err(OldNotInTable);
        }
        let epoch = swap.publish(table).map_err(Publish)?;
        st.replacement = None;
        st.live.remove(&info.old.region);
        st.deferred
            .push(DeferredSegment {
                region: info.old.region,
                epoch,
            });
        debug!("replacement published: {}", self.budget_locked(& st));
        Ok(epoch)
    }
}
