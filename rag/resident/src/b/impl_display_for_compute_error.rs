use crate::a::compute_error::ComputeError;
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
