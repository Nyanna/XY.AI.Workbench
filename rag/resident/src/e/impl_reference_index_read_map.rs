use std::sync::RwLockReadGuard;
use crate::c::entries::Entries;
use crate::a::entry_id::EntryId;
use crate::b::payload_index::PayloadIndex;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;

impl ReferenceIndex {
    pub(crate) fn read_map(&self) -> RwLockReadGuard<'_, Entries> {
        self.entries.read().unwrap_or_else(|e| e.into_inner())
    }
}
