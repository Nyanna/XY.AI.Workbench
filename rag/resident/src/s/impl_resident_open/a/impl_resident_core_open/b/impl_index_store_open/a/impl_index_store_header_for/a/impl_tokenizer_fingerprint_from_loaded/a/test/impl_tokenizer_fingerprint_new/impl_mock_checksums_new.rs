use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Mutex;
use std::vec::Vec;

impl MockChecksums {
    pub(crate) fn new(stored: Vec<(EntryId, u64)>) -> Self {
        MockChecksums {
            stored: Mutex::new(Ok(stored)),
            fail_for: Mutex::new(None),
        }
    }
}
