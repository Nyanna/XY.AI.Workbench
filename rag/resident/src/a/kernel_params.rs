use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Kernel argument block, passed by value as the only kernel argument.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KernelParams {
    pub(crate) slots_addr: u64,
    pub(crate) segments_addr: u64,
    pub(crate) query_addr: u64,
    pub(crate) out_addr: u64,
    pub(crate) completed_addr: u64,
    pub(crate) block_ctr_addr: u64,
    pub(crate) ring_cap: u32,
    pub(crate) head: u32,
    pub(crate) tail: u32,
    pub(crate) segment_count: u32,
    pub(crate) query_len: u32,
    pub(crate) _reserved: u32,
}
