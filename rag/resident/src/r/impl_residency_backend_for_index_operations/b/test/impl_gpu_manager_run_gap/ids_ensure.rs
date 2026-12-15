use crate::a::entry_id::EntryId;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn idsEnsure(list: &[EntryId]) -> Vec<u64> {
    list.iter().map(|id| id.0).collect()
}
