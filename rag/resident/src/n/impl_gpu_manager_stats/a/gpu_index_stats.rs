use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GpuIndexStats {
    pub(crate) segments: usize,
    pub(crate) resident_bytes: u64,
    pub(crate) pending_updates: usize,
}
