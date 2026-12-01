use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mock_decoder::MockDecoder;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::header_entry::headerEntry;
use std::default::Default;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn unavailableEntry() -> EntryStore {
    let file = LazyIndexFile::new(
        "/nonexistent/entry_store/missing",
        Arc::new(MockDecoder::new(&[])),
        OpenOptions::default(),
    );
    EntryStore::new(
        headerEntry(),
        Some(Arc::new(file)),
        Arc::new(MockChecksums::new(Vec::new())),
    )
}
