use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WriteResult {
    /// No overflow; `len` bytes are valid.
    Complete { region: RegionHandle, len: u64 },
    /// Overflow; `[0, valid_len)` is valid and the remainder belongs in the next region.
    Partial { region: RegionHandle, valid_len: u64, overflow_pos: u64 },
}

#[cfg(test)]
#[path = "test/write_result.rs"]
mod tests;
