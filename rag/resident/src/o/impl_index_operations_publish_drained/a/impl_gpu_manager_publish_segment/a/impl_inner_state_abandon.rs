use crate::f::allocator::Allocator;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::c::loaded_binding::LoadedBinding;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::e::readers::Readers;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use log::warn;
use std::result::Result::Err;
use crate::e::readers::Readers::None;

impl InnerState {
    /// Drops a segment that was not published; `release` hands it back to the arena.
    pub(crate) fn abandon(&self, seg: &LoadedSegmentTypes, release: bool) {
        {
            let mut state = lock(&self.state);
            for binding in &seg.bindings {
                state.in_flight.remove(&binding.entry.entry);
            }
            state.first_slots.remove(&seg.segment.region);
        }
        if release {
            if let Err(e) = self.services.arena().release(&seg.segment, None) {
                warn!("gpu_manager: segment not released: {e}");
            }
        }
    }
}
