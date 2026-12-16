use crate::b::cpu_compute_error::CpuComputeError::InvalidDim;
use crate::b::cpu_compute_error::CpuComputeError::RangeOutOfBounds;
use crate::b::cpu_compute_error::CpuComputeError::Shape;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_source::ShapeSource;
use std::fmt;

impl Display for CpuComputeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidDim => write!(f, "dim must be non-zero"),
            RangeOutOfBounds { start, end, slots } => {
                write!(f, "slot range {start}..{end} invalid for {slots} slots")
            }
            Shape { what, len, dim } => {
                write!(f, "{what} length {len} is not divisible by dim {dim}")
            }
        }
    }
}
