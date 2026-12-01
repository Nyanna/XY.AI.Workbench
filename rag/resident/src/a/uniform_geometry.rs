use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Equally sized entries in equally sized segments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UniformGeometry {
    pub(crate) entry_bytes: u64,
    pub(crate) entries_per_segment: u64,
}
