use crate::e::exec_error::ExecError::Arena;
use crate::e::exec_error::ExecError::ArenaExhausted;
use crate::e::exec_error::ExecError::Batch;
use crate::e::exec_error::ExecError::InvalidConfig;
use crate::e::exec_error::ExecError::Progress;
use crate::e::exec_error::ExecError::ProgressOutOfRange;
use crate::e::exec_error::ExecError::Region;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::e::exec_error::ExecError;
use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::fmt;

impl Display for ExecError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ArenaExhausted { .. } => write!(f, "Arena erschöpft"),
            InvalidConfig => write!(f, "invalid execution config"),
            Arena(e) => write!(f, "{e}"),
            Region(e) => write!(f, "region handle: {e}"),
            Batch(e) => write!(f, "batch: {e}"),
            Progress(e) => write!(f, "step progress: {e}"),
            ProgressOutOfRange { processed, input_len } => {
                write!(f, "processed {processed} bytes exceed input length {input_len}")
            }
        }
    }
}
