use crate::c::entry_set::EntrySet;
use std::iter::Iterator;

pub(crate) fn setLoadStrategy(ids: &[u64]) -> EntrySet {
    EntrySet::from_ids(ids.iter().copied())
}
