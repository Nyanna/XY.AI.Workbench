use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::header_entry::headerEntry;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn bare() -> (EntryStore, Arc<MockChecksums>) {
    let checks = Arc::new(MockChecksums::new(Vec::new()));
    (EntryStore::new(headerEntry(), None, checks.clone()), checks)
}
