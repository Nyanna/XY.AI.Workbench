use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::a::stamp::Stamp;
use std::iter::Iterator;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn capture_stamps(index: &dyn Index, entries: &[EntryId]) -> Vec<Option<Stamp>> {
    entries.iter().map(|&id| index.stamp(id)).collect()
}
