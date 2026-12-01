use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::with_file::with_file;
use std::result::Result::Err;

#[test]
fn verify_reports_first_failing_entry_ascending() {
    let (s, checks) = with_file(&[(1, 1), (2, 2), (3, 3)], "verify_mismatch");
    checks.set(3, 1);
    checks.set(2, 2);
    checks.reverse();
    match s.verify() {
        Err(VerifyError::Entry { entry, cause }) => {
            assert_eq!(entry, EntryId(2));
            assert!(cause.contains("checksum mismatch"), "{cause}");
        }
        other => panic!("unexpected {other:?}"),
    }
}
