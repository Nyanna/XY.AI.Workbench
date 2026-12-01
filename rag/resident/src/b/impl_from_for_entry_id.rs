use crate::a::entry_id::EntryId;
use crate::a::raw_entry_id::RawEntryId;
use std::convert::From;

impl From<RawEntryId> for EntryId {
    fn from(raw: RawEntryId) -> Self {
        EntryId(raw)
    }
}
