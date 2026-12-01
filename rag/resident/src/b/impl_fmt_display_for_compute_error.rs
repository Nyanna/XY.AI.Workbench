use crate::a::compute_error::ComputeError;
use std::fmt;

impl fmt::Display for ComputeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComputeError::Mismatch(m) => write!(f, "operand mismatch: {m}"),
            ComputeError::Overflow => write!(f, "dimension computation overflows"),
            ComputeError::GpuUnavailable(m) => write!(f, "gpu unavailable: {m}"),
            ComputeError::Backend(m) => write!(f, "backend error: {m}"),
        }
    }
}
