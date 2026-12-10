use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_decoder::MockDecoder;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::vec_of::vec_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_decoder::with_decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;
use std::option::Option::Some;

#[test]
fn export_errors_change_nothing() {
    let (s, checks) = with_file(&[(1, 1), (2, 2)], "export_errors");
    s.upsert(EntryId(3), &vec_of(3), b"").unwrap();
    checks.fail_stored("io");
    assert!(s.export().is_err());
    assert!(s.is_dirty());
    assert_eq!(s.change_seq(), 1);
    let (s, checks) = with_file(&[(1, 1), (2, 2)], "export_missing");
    s.upsert(EntryId(3), &vec_of(3), b"").unwrap();
    checks.remove_stored(2);
    let err = s.export().unwrap_err();
    assert!(err.0.contains("no stored checksum"), "{err}");
    let mut d = MockDecoder::new(&[(1, 1)]);
    d.short_vector_id = Some(1);
    let (s, _) = with_decoder(d, "export_short");
    s.upsert(EntryId(3), &vec_of(3), b"").unwrap();
    assert!(s.export().is_err());
    let mut d = MockDecoder::new(&[(1, 1)]);
    d.fail_rows = true;
    let (s, _) = with_decoder(d, "export_rows");
    s.upsert(EntryId(3), &vec_of(3), b"").unwrap();
    assert!(s.export().is_err());
    assert!(s.is_dirty());
}
