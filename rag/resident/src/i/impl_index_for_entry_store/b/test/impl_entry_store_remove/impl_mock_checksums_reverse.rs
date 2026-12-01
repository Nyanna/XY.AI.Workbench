use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;

impl MockChecksums {
    pub(crate) fn reverse(&self) {
        self.stored.lock().unwrap().as_mut().unwrap().reverse();
    }
}
