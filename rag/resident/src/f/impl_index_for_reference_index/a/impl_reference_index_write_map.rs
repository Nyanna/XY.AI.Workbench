use crate::c::entries::Entries;
use crate::a::entry_id::EntryId;
use crate::b::payload_index::PayloadIndex;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use std::sync::RwLockWriteGuard;

impl ReferenceIndex {
    pub(crate) fn write_map(&self) -> RwLockWriteGuard<'_, Entries> {
        self.entries.write().unwrap_or_else(|e| e.into_inner())
    }
}
