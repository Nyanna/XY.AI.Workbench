use crate::e::entry_store::EntryStore;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::bare::bare;
use std::result::Result::Ok;

#[test]
fn verify_without_file_is_ok() {
    let (s, _) = bare();
    assert_eq!(s.verify(), Ok(()));
}
