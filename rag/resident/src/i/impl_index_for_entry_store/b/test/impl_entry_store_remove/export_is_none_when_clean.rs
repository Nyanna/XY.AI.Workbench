use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::with_file::with_file;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn export_is_none_when_clean() {
    let (s, _) = with_file(&[(1, 1)], "export_clean");
    assert_eq!(s.export(), Ok(None));
}
