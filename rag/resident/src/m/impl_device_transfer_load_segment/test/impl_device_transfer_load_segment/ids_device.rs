use crate::a::entry_id::EntryId;
use std::iter::Iterator;
use std::vec::Vec;
use std::ops::Range;

pub(crate) fn idsDevice(range: Range<u64>) -> Vec<EntryId> {
    range.map(EntryId).collect()
}
