use crate::b::checksum_provider::ChecksumProvider;
use crate::a::entry_id::EntryId;
use crate::d::payload_checksums::PayloadChecksums;
use crate::d::compute_checksum_parts::compute_checksum_parts;
use crate::d::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::payload_checksums_fn::payload_checksums;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::temp_file_entry::temp_fileEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
use std::path::Path;
use std::result::Result::Ok;

#[test]
fn payload_checksums_use_the_entry_checksum() {
    let c = payload_checksums();
    let vector = vec_of(3);
    let meta = crate::d::encode_meta_parts::encode_meta_parts("dir/a.txt", 4, 9);
    assert_eq!(
        c.checksum(EntryId(1), & vector, & meta), Ok(compute_checksum_parts(& vector,
        "dir/a.txt", 4, 9))
    );
    assert_eq!(
        c.checksum(EntryId(1), & vector, b""), Ok(compute_checksum_parts(& vector, "", 0,
        0))
    );
    assert!(c.checksum(EntryId(1), & vector, b"xyz").is_err());
    assert!(c.stored_checksums(Path::new("/nonexistent/entry_store/missing")).is_err());
    let garbage = temp_fileEntry("garbage", b"not a parquet file");
    assert!(c.stored_checksums(& garbage).is_err());
}
