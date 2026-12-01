use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;

pub(crate) struct EntryIndex {
    pub(crate) id: EntryId,
    pub(crate) stamp: Stamp,
    pub(crate) row: u64,
}
