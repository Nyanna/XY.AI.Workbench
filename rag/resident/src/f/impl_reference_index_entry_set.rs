use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::b::payload_index::PayloadIndex;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use std::iter::Iterator;

impl ReferenceIndex {
    pub(crate) fn entry_set(&self) -> EntrySet {
        let map = self.read_map();
        EntrySet::from_ids(map.keys().map(|id| id.0))
    }
}
