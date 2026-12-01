use crate::b::entry_data::EntryData;
use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct SnapshotEntry {
    pub(crate) id: EntryId,
    pub(crate) stamp: Stamp,
    pub(crate) data: EntryData,
}
