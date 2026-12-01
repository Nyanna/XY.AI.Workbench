use crate::f::entry_address::EntryAddress;
use std::clone::Clone;
use std::ops::Range;

impl EntryAddress {
    /// Arena range `offset .. offset + total_bytes`.
    pub(crate) fn range(&self) -> Range<u64> {
        self.range.clone()
    }
}
