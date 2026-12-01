use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;

impl SegmentTable {
    /// Removes the first occurrence of `region`, keeping the order; `false` if missing.
    pub(crate) fn remove(&mut self, region: &RegionHandle) -> bool {
        match self.segments.iter().position(|r| r == region) {
            Some(i) => {
                self.segments.remove(i);
                true
            }
            None => false,
        }
    }
}
