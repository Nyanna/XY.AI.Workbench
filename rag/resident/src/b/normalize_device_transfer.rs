use crate::a::entry_id::EntryId;
use std::vec::Vec;

pub(crate) fn normalizeDeviceTransfer(entries: &[EntryId]) -> Vec<EntryId> {
    let mut sorted = entries.to_vec();
    sorted.sort();
    sorted.dedup();
    sorted
}
