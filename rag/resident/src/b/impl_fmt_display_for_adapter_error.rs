use crate::a::adapter_error::AdapterError;
use std::fmt;

impl fmt::Display for AdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdapterError::UnsupportedLibDType(d) => {
                write!(f, "library dtype {d} has no engine equivalent")
            }
            AdapterError::NotElementMultiple { bytes, elem_size } => {
                write!(f, "{bytes} bytes is not a multiple of element size {elem_size}")
            }
            AdapterError::Overflow => write!(f, "size computation overflows"),
            AdapterError::OutOfBounds { offset, len, block_len } => {
                write!(f, "region [{offset}, +{len}) exceeds block of {block_len} bytes")
            }
            AdapterError::LayoutExceedsRegion { required, region_len } => {
                write!(f, "layout needs {required} bytes but region holds {region_len}")
            }
            AdapterError::NotContiguous => write!(f, "layout is not contiguous"),
            AdapterError::Misaligned { addr, align } => {
                write!(f, "device address {addr:#x} is not aligned to {align} bytes")
            }
            AdapterError::Mismatch(m) => write!(f, "operand mismatch: {m}"),
            AdapterError::UnknownKernel(n) => write!(f, "unknown kernel '{n}'"),
            AdapterError::Library(m) => write!(f, "library error: {m}"),
        }
    }
}
