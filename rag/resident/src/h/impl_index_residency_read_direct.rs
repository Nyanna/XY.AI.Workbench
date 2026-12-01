use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::g::index_residency::IndexResidency;
use crate::f::inner_index::InnerIndex;
use crate::b::payload_index::PayloadIndex;
use std::option::Option;

impl IndexResidency {
    /// Synchronous pass-through to the index on the calling thread; `None` if not attached.
    pub(crate) fn read_direct(&self, id: EntryId) -> Option<PayloadIndex> {
        self.inner.index.get().map(|index| index.read(id))
    }
}
