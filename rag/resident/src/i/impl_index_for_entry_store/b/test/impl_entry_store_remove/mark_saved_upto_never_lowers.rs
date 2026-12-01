use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::bare::bare;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::vec_of::vec_of;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn mark_saved_upto_never_lowers() {
    let (s, _) = bare();
    s.upsert(EntryId(1), &vec_of(1), b"").unwrap();
    s.upsert(EntryId(2), &vec_of(2), b"").unwrap();
    let exported = s.export().unwrap().unwrap();
    s.upsert(EntryId(3), &vec_of(3), b"").unwrap();
    s.mark_saved_upto(exported.seq);
    assert!(s.is_dirty());
    s.mark_saved_upto(3);
    assert!(! s.is_dirty());
    assert_eq!(s.export(), Ok(None));
    s.mark_saved_upto(1);
    assert!(! s.is_dirty());
    s.upsert(EntryId(4), &vec_of(4), b"").unwrap();
    assert!(s.is_dirty());
}
