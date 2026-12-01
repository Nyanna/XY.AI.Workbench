use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use std::fmt;

impl fmt::Display for BatchErrorKernel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchErrorKernel::UnknownBatch(id) => write!(f, "unknown batch {}", id.0),
            BatchErrorKernel::InvalidSpec(msg) => write!(f, "invalid batch spec: {msg}"),
            BatchErrorKernel::Busy => write!(f, "batch is running"),
            BatchErrorKernel::NeedsRanges => write!(f, "batch needs new ranges"),
            BatchErrorKernel::AlreadyFinished => write!(f, "batch already finished"),
            BatchErrorKernel::Executor(msg) => write!(f, "executor failed: {msg}"),
        }
    }
}
