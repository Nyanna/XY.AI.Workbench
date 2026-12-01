use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;

impl SegmentTable {
    /// Replaces the first occurrence of `old` in place; `false` if `old` is missing.
    pub(crate) fn replace(&mut self, old: &RegionHandle, new: RegionHandle) -> bool {
        match self.segments.iter().position(|r| r == old) {
            Some(i) => {
                self.segments[i] = new;
                true
            }
            None => false,
        }
    }
}
