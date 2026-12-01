use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use std::cmp::PartialEq;

impl MockChecksums {
    pub(crate) fn remove_stored(&self, id: u64) {
        self.stored.lock().unwrap().as_mut().unwrap().retain(|p| p.0 != EntryId(id));
    }
}
