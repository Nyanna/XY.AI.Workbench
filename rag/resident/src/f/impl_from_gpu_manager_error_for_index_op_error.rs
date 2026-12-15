use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::convert::From;
use std::string::ToString;
use crate::a::index_op_error::IndexOpError::ArenaExhausted;
use crate::a::index_op_error::IndexOpError::Transfer;
use crate::d::segment_arena_error::SegmentArenaError::Exhausted;
use crate::e::gpu_manager_error::GpuManagerError::Arena;

impl From<GpuManagerError> for IndexOpError {
    fn from(e: GpuManagerError) -> Self {
        match e {
            Arena(
                Exhausted { requested, available },
            ) => {
                ArenaExhausted {
                    requested,
                    available,
                }
            }
            other => Transfer(other.to_string()),
        }
    }
}
