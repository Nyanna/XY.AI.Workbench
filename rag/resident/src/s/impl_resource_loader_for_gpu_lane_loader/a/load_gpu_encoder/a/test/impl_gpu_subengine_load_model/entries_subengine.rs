use crate::a::entry_id::EntryId;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn entriesSubengine(ids: &[u64]) -> Vec<EntryId> {
    ids.iter().map(|id| EntryId(*id)).collect()
}
