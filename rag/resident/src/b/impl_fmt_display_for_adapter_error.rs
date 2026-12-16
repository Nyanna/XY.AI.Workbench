use crate::a::adapter_error::AdapterError::LayoutExceedsRegion;
use crate::a::adapter_error::AdapterError::Library;
use crate::a::adapter_error::AdapterError::Misaligned;
use crate::a::adapter_error::AdapterError::Mismatch;
use crate::a::adapter_error::AdapterError::NotContiguous;
use crate::a::adapter_error::AdapterError::NotElementMultiple;
use crate::a::adapter_error::AdapterError::OutOfBounds;
use crate::a::adapter_error::AdapterError::Overflow;
use crate::a::adapter_error::AdapterError::UnknownKernel;
use crate::a::adapter_error::AdapterError::UnsupportedLibDType;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::adapter_error::AdapterError;
use std::fmt;

impl Display for AdapterError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            UnsupportedLibDType(d) => {
                write!(f, "library dtype {d} has no engine equivalent")
            }
            NotElementMultiple { bytes, elem_size } => {
                write!(f, "{bytes} bytes is not a multiple of element size {elem_size}")
            }
            Overflow => write!(f, "size computation overflows"),
            OutOfBounds { offset, len, block_len } => {
                write!(f, "region [{offset}, +{len}) exceeds block of {block_len} bytes")
            }
            LayoutExceedsRegion { required, region_len } => {
                write!(f, "layout needs {required} bytes but region holds {region_len}")
            }
            NotContiguous => write!(f, "layout is not contiguous"),
            Misaligned { addr, align } => {
                write!(f, "device address {addr:#x} is not aligned to {align} bytes")
            }
            Mismatch(m) => write!(f, "operand mismatch: {m}"),
            UnknownKernel(n) => write!(f, "unknown kernel '{n}'"),
            Library(m) => write!(f, "library error: {m}"),
        }
    }
}
