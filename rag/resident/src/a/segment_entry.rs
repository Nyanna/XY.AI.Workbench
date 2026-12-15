use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Segment table entry in device memory.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SegmentEntry {
    pub(crate) base: u64,
    pub(crate) lens_addr: u64,
    pub(crate) stride_bytes: u64,
    pub(crate) first_slot: u32,
    pub(crate) slot_count: u32,
    pub(crate) pad_len: u32,
    pub(crate) _reserved: u32,
}

#[cfg(test)]
#[path = "test/segment_entry.rs"]
mod tests;
