use crate::c::entry_set::EntrySet;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn ids(set: &EntrySet) -> Vec<u64> {
    set.iter().collect()
}
