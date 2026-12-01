use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AddrLayoutError {
    Overflow,
    TooManyEntries,
    Overlap,
    CountMismatch { expected: usize, got: usize },
    ZeroStride,
}

#[cfg(test)]
#[path = "test/addr_layout_error.rs"]
mod tests;
