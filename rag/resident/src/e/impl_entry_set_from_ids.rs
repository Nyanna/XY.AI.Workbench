use crate::c::entry_set::EntrySet;
use crate::a::raw_entry_id::RawEntryId;
use crate::a::run::Run;
use crate::b::coalesce::coalesce;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl EntrySet {
    pub(crate) fn from_ids<I: IntoIterator<Item = RawEntryId>>(ids: I) -> Self {
        let mut v: Vec<RawEntryId> = ids.into_iter().collect();
        v.sort_unstable();
        v.dedup();
        let runs: Vec<Run> = v.into_iter().map(|i| (i, i)).collect();
        Self::from_normalized(coalesce(runs))
    }
}

#[cfg(test)]
#[path = "test/impl_entry_set_from_ids.rs"]
mod tests;
