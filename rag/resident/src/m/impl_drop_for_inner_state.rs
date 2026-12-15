use crate::f::allocator::Allocator;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::e::readers::Readers;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::state_state::StateState;
use crate::g::unpublished::Unpublished;
use log::warn;
use std::ops::Drop;
use std::result::Result::Err;
use crate::e::readers::Readers::None;
use std::mem::take;

impl Drop for InnerState {
    fn drop(&mut self) {
        let state = self.state.get_mut().unwrap_or_else(|e| e.into_inner());
        for open in take(&mut state.unpublished) {
            if let Err(e) = self.services.arena().release(&open.segment, None) {
                warn!("gpu_manager: unpublished segment not released: {e}");
            }
        }
    }
}
