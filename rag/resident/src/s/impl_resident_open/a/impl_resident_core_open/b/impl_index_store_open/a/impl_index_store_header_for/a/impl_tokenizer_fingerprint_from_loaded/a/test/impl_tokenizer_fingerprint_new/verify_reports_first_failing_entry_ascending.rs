use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;
use std::result::Result::Err;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError::Entry;

#[test]
fn verify_reports_first_failing_entry_ascending() {
    let (s, checks) = with_file(&[(1, 1), (2, 2), (3, 3)], "verify_mismatch");
    checks.set(3, 1);
    checks.set(2, 2);
    checks.reverse();
    match s.verify() {
        Err(Entry { entry, cause }) => {
            assert_eq!(entry, EntryId(2));
            assert!(cause.contains("checksum mismatch"), "{cause}");
        }
        other => panic!("unexpected {other:?}"),
    }
}
