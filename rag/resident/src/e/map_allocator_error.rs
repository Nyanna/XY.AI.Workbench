use crate::b::allocator_error::AllocatorError;
use crate::d::segment_arena_error::SegmentArenaError;

pub(crate) fn map_allocator_error(e: AllocatorError, requested: u64) -> SegmentArenaError {
    match e {
        AllocatorError::OutOfMemory { free, .. } => {
            SegmentArenaError::Exhausted {
                requested,
                available: free,
            }
        }
        AllocatorError::StaleRegion => SegmentArenaError::StaleRegion,
        other => SegmentArenaError::Allocator(other),
    }
}
