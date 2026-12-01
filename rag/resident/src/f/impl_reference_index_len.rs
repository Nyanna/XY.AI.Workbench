use crate::a::entry_id::EntryId;
use crate::b::payload_index::PayloadIndex;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;

impl ReferenceIndex {
    pub(crate) fn len(&self) -> usize {
        self.read_map().len()
    }
}

#[cfg(test)]
#[path = "test/impl_reference_index_len.rs"]
mod tests;
