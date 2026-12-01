use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Kernel run state, supplied by the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KernelMode {
    /// The kernel does not read these structures while a gap is open.
    Batch,
    /// The kernel may read during the gap; torn reads are possible.
    Persistent,
}
