use crate::b::allocator_error::AllocatorError::OutOfMemory;
use crate::d::segment_arena_error::SegmentArenaError::Allocator;
use crate::d::segment_arena_error::SegmentArenaError::Exhausted;
use crate::b::allocator_error::AllocatorError;
use crate::d::segment_arena_error::SegmentArenaError;

pub(crate) fn map_allocator_error(e: AllocatorError, requested: u64) -> SegmentArenaError {
    match e {
        OutOfMemory { free, .. } => {
            Exhausted {
                requested,
                available: free,
            }
        }
        AllocatorError::StaleRegion => SegmentArenaError::StaleRegion,
        other => Allocator(other),
    }
}
