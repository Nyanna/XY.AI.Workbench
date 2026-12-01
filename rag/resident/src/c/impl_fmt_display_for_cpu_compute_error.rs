use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_source::ShapeSource;
use std::fmt;

impl fmt::Display for CpuComputeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CpuComputeError::InvalidDim => write!(f, "dim must be non-zero"),
            CpuComputeError::RangeOutOfBounds { start, end, slots } => {
                write!(f, "slot range {start}..{end} invalid for {slots} slots")
            }
            CpuComputeError::Shape { what, len, dim } => {
                write!(f, "{what} length {len} is not divisible by dim {dim}")
            }
        }
    }
}
