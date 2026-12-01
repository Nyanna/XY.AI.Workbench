use crate::c::entry_set::EntrySet;
use crate::a::raw_entry_id::RawEntryId;
use crate::a::run::Run;
use crate::b::coalesce::coalesce;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Range;
use std::vec::Vec;

impl EntrySet {
    pub(crate) fn from_ranges<I: IntoIterator<Item = Range<RawEntryId>>>(ranges: I) -> Self {
        let mut v: Vec<Run> = ranges
            .into_iter()
            .filter(|r| r.start < r.end)
            .map(|r| (r.start, r.end - 1))
            .collect();
        v.sort_unstable();
        Self::from_normalized(coalesce(v))
    }
}

#[cfg(test)]
#[path = "test/impl_entry_set_from_ranges.rs"]
mod tests;
