use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use std::ops::DerefMut;
use std::result::Result::Err;
use std::string::ToString;

impl MockChecksums {
    pub(crate) fn fail_stored(&self, text: &str) {
        *self.stored.lock().unwrap() = Err(text.to_string());
    }
}
