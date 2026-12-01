use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AdapterError {
    UnsupportedLibDType(String),
    NotElementMultiple { bytes: u64, elem_size: usize },
    Overflow,
    OutOfBounds { offset: u64, len: u64, block_len: u64 },
    LayoutExceedsRegion { required: u64, region_len: u64 },
    NotContiguous,
    Misaligned { addr: u64, align: usize },
    Mismatch(String),
    UnknownKernel(String),
    Library(String),
}

#[cfg(test)]
#[path = "test/adapter_error.rs"]
mod tests;
