use std::ops::Range;
use crate::a::entry_id::EntryId;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn idsDevice(range: Range<u64>) -> Vec<EntryId> {
    range.map(EntryId).collect()
}
