use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::a::batch_id::BatchId;
use std::fmt;
use crate::b::batch_error_kernel::BatchErrorKernel::AlreadyFinished;
use crate::b::batch_error_kernel::BatchErrorKernel::Busy;
use crate::b::batch_error_kernel::BatchErrorKernel::Executor;
use crate::b::batch_error_kernel::BatchErrorKernel::InvalidSpec;
use crate::b::batch_error_kernel::BatchErrorKernel::NeedsRanges;
use crate::b::batch_error_kernel::BatchErrorKernel::UnknownBatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for BatchErrorKernel {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            UnknownBatch(id) => write!(f, "unknown batch {}", id.0),
            InvalidSpec(msg) => write!(f, "invalid batch spec: {msg}"),
            Busy => write!(f, "batch is running"),
            NeedsRanges => write!(f, "batch needs new ranges"),
            AlreadyFinished => write!(f, "batch already finished"),
            Executor(msg) => write!(f, "executor failed: {msg}"),
        }
    }
}
