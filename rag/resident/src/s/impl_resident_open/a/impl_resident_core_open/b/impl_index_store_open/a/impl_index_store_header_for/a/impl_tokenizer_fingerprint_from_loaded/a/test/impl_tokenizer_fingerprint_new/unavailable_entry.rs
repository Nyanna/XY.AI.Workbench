use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_checksums::MockChecksums;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_decoder::MockDecoder;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_entry::headerEntry;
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
