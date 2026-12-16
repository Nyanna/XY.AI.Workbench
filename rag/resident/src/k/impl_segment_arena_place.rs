use crate::b::allocator_error::AllocatorError::AllocationFailed;
use crate::d::segment_arena_error::SegmentArenaError::Allocator as SegmentArenaErrorAllocator;
use crate::f::allocator::Allocator;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::align_up_segment::align_upSegment;
use crate::e::map_allocator_error::map_allocator_error;
use log::warn;
use std::borrow::Borrow;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    /// Allocates a region of `region_len` bytes and aligns a segment of `len` bytes inside it.
    pub(crate) fn place(&self, region_len: u64, len: u64) -> Result<Segment, SegmentArenaError> {
        let region = self
            .alloc()
            .allocate(region_len)
            .map_err(|e| map_allocator_error(e, region_len))?;
        let aligned = align_upSegment(region.offset(), self.config.alignment)
            .and_then(|offset| {
                let end = offset.checked_add(len)?;
                let region_end = region.offset().checked_add(region.len())?;
                (end <= region_end).then_some(offset)
            });
        match aligned {
            Some(offset) => Ok(Segment { region, offset, len }),
            None => {
                if let Err(e) = self.alloc().free(&region) {
                    warn!("misfit region at offset {} not freed: {e}", region.offset());
                }
                Err(SegmentArenaErrorAllocator(AllocationFailed))
            }
        }
    }
}
