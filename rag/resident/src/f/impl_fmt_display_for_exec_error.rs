use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::e::exec_error::ExecError;
use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::fmt;

impl fmt::Display for ExecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExecError::ArenaExhausted { .. } => write!(f, "Arena erschöpft"),
            ExecError::InvalidConfig => write!(f, "invalid execution config"),
            ExecError::Arena(e) => write!(f, "{e}"),
            ExecError::Region(e) => write!(f, "region handle: {e}"),
            ExecError::Batch(e) => write!(f, "batch: {e}"),
            ExecError::Progress(e) => write!(f, "step progress: {e}"),
            ExecError::ProgressOutOfRange { processed, input_len } => {
                write!(f, "processed {processed} bytes exceed input length {input_len}")
            }
        }
    }
}
