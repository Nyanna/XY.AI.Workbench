use crate::c::entry_set::EntrySet;
use crate::a::raw_entry_id::RawEntryId;
use std::iter::Iterator;
use std::ops::RangeInclusive;
use std::vec::Vec;

impl EntrySet {
    pub(crate) fn runs(&self) -> Vec<RangeInclusive<RawEntryId>> {
        self.run_slice().iter().map(|&(s, e)| s..=e).collect()
    }
}

#[cfg(test)]
#[path = "test/impl_entry_set_runs.rs"]
mod tests;
