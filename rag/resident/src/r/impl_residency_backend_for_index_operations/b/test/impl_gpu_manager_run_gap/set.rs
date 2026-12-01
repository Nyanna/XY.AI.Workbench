use crate::c::entry_set::EntrySet;
use std::iter::Iterator;

pub(crate) fn set(ids: &[u64]) -> EntrySet {
    EntrySet::from_ids(ids.iter().copied())
}
