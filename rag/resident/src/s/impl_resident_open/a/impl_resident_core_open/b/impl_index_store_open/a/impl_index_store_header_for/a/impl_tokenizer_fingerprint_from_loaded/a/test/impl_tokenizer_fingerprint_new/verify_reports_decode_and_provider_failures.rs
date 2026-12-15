use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_decoder::MockDecoder;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_decoder::with_decoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::with_file::with_file;
use std::convert::Into;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError::Entry;

#[test]
fn verify_reports_decode_and_provider_failures() {
    let mut d = MockDecoder::new(&[(1, 1), (2, 2)]);
    d.short_vector_id = Some(2);
    let (s, _) = with_decoder(d, "verify_short");
    match s.verify() {
        Err(Entry { entry, cause }) => {
            assert_eq!(entry, EntryId(2));
            assert!(cause.contains("decode failure"), "{cause}");
        }
        other => panic!("unexpected {other:?}"),
    }
    let (s, checks) = with_file(&[(1, 1), (2, 2)], "verify_provider");
    *checks.fail_for.lock().unwrap() = Some(EntryId(2));
    assert_eq!(
        s.verify(), Err(VerifyError::Entry { entry : EntryId(2), cause : "rejected"
        .into() })
    );
    let (s, checks) = with_file(&[(1, 1)], "verify_stored");
    checks.fail_stored("io");
    assert_eq!(s.verify(), Err(VerifyError::Other("io".into())));
    let mut d = MockDecoder::new(&[(1, 1)]);
    d.fail_rows = true;
    let (s, _) = with_decoder(d, "verify_rows");
    assert!(matches!(s.verify(), Err(VerifyError::Entry { entry : EntryId(1), .. })));
}
