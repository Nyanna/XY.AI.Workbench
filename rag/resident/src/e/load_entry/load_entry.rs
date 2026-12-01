use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::c::loaded_entry::LoadedEntry;
use crate::e::load_entry::a::max_load_retries::MAX_LOAD_RETRIES;
use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

/// Reads an entry in the order stamp, read, stamp. `None` if the entry is missing.
///
/// The returned stamp is never newer than the returned data.
pub(crate) fn load_entry(index: &dyn Index, id: EntryId) -> Option<LoadedEntry> {
    let mut first: Option<Stamp> = None;
    let mut retries = 0;
    loop {
        let before = index.stamp(id)?;
        let first_stamp = *first.get_or_insert(before);
        let payload = index.read(id);
        let after = index.stamp(id);
        if after == Some(before) {
            return Some(LoadedEntry {
                stamp: before,
                payload,
                retries,
            });
        }
        if retries >= MAX_LOAD_RETRIES {
            return Some(LoadedEntry {
                stamp: first_stamp,
                payload,
                retries,
            });
        }
        retries += 1;
    }
}
