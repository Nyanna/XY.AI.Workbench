use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::convert::From;
use std::string::ToString;

impl From<GpuManagerError> for IndexOpError {
    fn from(e: GpuManagerError) -> Self {
        match e {
            GpuManagerError::Arena(
                SegmentArenaError::Exhausted { requested, available },
            ) => {
                IndexOpError::ArenaExhausted {
                    requested,
                    available,
                }
            }
            other => IndexOpError::Transfer(other.to_string()),
        }
    }
}
