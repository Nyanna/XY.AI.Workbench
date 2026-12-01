use crate::e::entry_store::EntryStore;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::h::impl_entry_store_verify::a::verify_error::VerifyError;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::bare::bare;
use std::result::Result::Ok;

#[test]
fn verify_without_file_is_ok() {
    let (s, _) = bare();
    assert_eq!(s.verify(), Ok(()));
}
