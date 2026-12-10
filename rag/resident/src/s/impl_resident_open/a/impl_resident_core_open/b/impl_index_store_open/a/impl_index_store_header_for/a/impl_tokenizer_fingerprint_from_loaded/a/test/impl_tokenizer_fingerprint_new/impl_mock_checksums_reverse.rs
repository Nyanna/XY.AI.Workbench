use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;

impl MockChecksums {
    pub(crate) fn reverse(&self) {
        self.stored.lock().unwrap().as_mut().unwrap().reverse();
    }
}
