use crate::a::compute_error::ComputeError;
use std::fmt;
use crate::a::compute_error::ComputeError::Backend;
use crate::a::compute_error::ComputeError::GpuUnavailable;
use crate::a::compute_error::ComputeError::Mismatch;
use crate::a::compute_error::ComputeError::Overflow;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ComputeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Mismatch(m) => write!(f, "operand mismatch: {m}"),
            Overflow => write!(f, "dimension computation overflows"),
            GpuUnavailable(m) => write!(f, "gpu unavailable: {m}"),
            Backend(m) => write!(f, "backend error: {m}"),
        }
    }
}
