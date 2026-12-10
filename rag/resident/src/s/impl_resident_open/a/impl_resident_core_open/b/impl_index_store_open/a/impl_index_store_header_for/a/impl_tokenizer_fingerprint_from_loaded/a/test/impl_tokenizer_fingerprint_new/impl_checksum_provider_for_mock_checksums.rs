use crate::b::checksum_provider::ChecksumProvider;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mix::mix;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::Deref;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl ChecksumProvider for MockChecksums {
    fn checksum(&self, id: EntryId, vector: &[u8], meta: &[u8]) -> Result<u64, String> {
        if meta == b"bad" || *self.fail_for.lock().unwrap() == Some(id) {
            return Err("rejected".to_string());
        }
        Ok(mix(id, vector, meta))
    }

    fn stored_checksums(&self, _: &Path) -> Result<Vec<(EntryId, u64)>, String> {
        self.stored.lock().unwrap().clone()
    }
}
