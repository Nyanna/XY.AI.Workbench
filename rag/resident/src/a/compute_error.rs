use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ComputeError {
    /// Wrong operand count or incompatible shapes.
    Mismatch(String),
    Overflow,
    /// GPU acceleration is not available.
    GpuUnavailable(String),
    /// Error reported by the GPU library or the adapter.
    Backend(String),
}

#[cfg(test)]
#[path = "test/compute_error.rs"]
mod tests;
