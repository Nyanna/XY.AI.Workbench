use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use std::cmp::PartialEq;

impl MockChecksums {
    pub(crate) fn set(&self, id: u64, value: u64) {
        let mut guard = self.stored.lock().unwrap();
        for pair in guard.as_mut().unwrap().iter_mut() {
            if pair.0 == EntryId(id) {
                pair.1 = value;
            }
        }
    }
}
