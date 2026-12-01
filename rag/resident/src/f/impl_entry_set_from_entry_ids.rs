use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::a::raw_entry_id::RawEntryId;
use std::convert::From;
use std::iter::IntoIterator;
use std::iter::Iterator;

impl EntrySet {
    pub(crate) fn from_entry_ids<I: IntoIterator<Item = EntryId>>(ids: I) -> Self {
        Self::from_ids(ids.into_iter().map(RawEntryId::from))
    }
}
