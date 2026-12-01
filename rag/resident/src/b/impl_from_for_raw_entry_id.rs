use crate::a::entry_id::EntryId;
use crate::a::raw_entry_id::RawEntryId;
use std::convert::From;

impl From<EntryId> for RawEntryId {
    fn from(id: EntryId) -> Self {
        id.0
    }
}
