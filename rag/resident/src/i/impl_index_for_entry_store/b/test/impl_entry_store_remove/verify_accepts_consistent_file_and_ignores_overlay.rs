use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::vec_of::vec_of;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::with_file::with_file;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn verify_accepts_consistent_file_and_ignores_overlay() {
    let (s, _) = with_file(&[(1, 1), (2, 2), (3, 3)], "verify_ok");
    assert_eq!(s.verify(), Ok(()));
    s.upsert(EntryId(2), &vec_of(0), b"changed").unwrap();
    let seq = s.change_seq();
    assert_eq!(s.verify(), Ok(()));
    assert_eq!(s.change_seq(), seq);
    assert_eq!(s.max_stamp(), Some(Stamp(4)));
}
