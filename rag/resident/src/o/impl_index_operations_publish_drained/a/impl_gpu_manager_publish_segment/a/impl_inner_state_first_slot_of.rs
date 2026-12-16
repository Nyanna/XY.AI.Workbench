use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::c::segment_view::SegmentView;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use crate::e::gpu_manager_error::GpuManagerError::SegmentLimit;
use std::convert::From;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl InnerState {
    /// The permanent first slot of a segment; segments of unknown origin get a new range.
    pub(crate) fn first_slot_of(&self, seg: &LoadedSegmentTypes) -> Result<u32, GpuManagerError> {
        let mut state = lock(&self.state);
        if let Some(first) = state.first_slots.get(&seg.segment.region) {
            return Ok(*first);
        }
        let first = state.next_first_slot;
        let end = first + u64::from(seg.view.slot_count());
        if end > u64::from(u32::MAX) {
            return Err(SegmentLimit);
        }
        state.next_first_slot = end;
        state.first_slots.insert(seg.segment.region, first as u32);
        Ok(first as u32)
    }
}
