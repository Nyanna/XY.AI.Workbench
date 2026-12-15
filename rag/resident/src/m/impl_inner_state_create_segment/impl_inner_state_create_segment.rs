use crate::f::allocator::Allocator;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::e::readers::Readers;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::state_state::StateState;
use crate::g::unpublished::Unpublished;
use crate::a::lock::lock;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::e::gpu_manager_error::GpuManagerError::Arena;
use crate::e::readers::Readers::None;

impl InnerState {
    /// Allocates a segment and registers it as unpublished. Nothing stays behind on failure.
    pub(crate) fn create_segment(&self) -> Result<(), GpuManagerError> {
        let arena = self.services.arena();
        let segment = arena
            .allocate(self.cfg.segment_bytes)
            .map_err(Arena)?;
        match self.build_unpublished(segment) {
            Ok(open) => {
                lock(&self.state).unpublished.push(open);
                Ok(())
            }
            Err(e) => {
                if let Err(release) = arena.release(&segment, None) {
                    warn!(
                        "gpu_manager: segment not released after failed setup: {release}"
                    );
                }
                Err(e)
            }
        }
    }
}
