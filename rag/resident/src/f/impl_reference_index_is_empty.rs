use crate::a::entry_id::EntryId;
use crate::b::payload_index::PayloadIndex;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;

impl ReferenceIndex {
    pub(crate) fn is_empty(&self) -> bool {
        self.read_map().is_empty()
    }
}
