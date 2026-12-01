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
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::file_meta_fn::file_meta;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::header_entry::headerEntry;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::mix::mix;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::temp_file_entry::temp_fileEntry;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::vec_of::vec_of;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;

pub(crate) fn with_decoder(decoder: MockDecoder, name: &str) -> (EntryStore, Arc<MockChecksums>) {
    let stored = decoder
        .ids
        .iter()
        .map(|&(id, _)| {
            (EntryId(id), mix(EntryId(id), &vec_of(id as u8), &file_meta(id)))
        })
        .collect();
    let checks = Arc::new(MockChecksums::new(stored));
    let file = LazyIndexFile::new(
        temp_fileEntry(name, b"dummy"),
        Arc::new(decoder),
        OpenOptions::default(),
    );
    (EntryStore::new(headerEntry(), Some(Arc::new(file)), checks.clone()), checks)
}
