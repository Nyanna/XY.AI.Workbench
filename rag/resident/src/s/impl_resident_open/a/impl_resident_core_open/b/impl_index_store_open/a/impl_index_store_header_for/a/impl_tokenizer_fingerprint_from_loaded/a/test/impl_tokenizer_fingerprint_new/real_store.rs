use crate::e::entry_store::EntryStore;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_row::FileRow;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_options::OpenOptions;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use crate::d::compute_checksum_parts::compute_checksum_parts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_entry::headerEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::parquet_bytes::parquet_bytes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::temp_file_entry::temp_fileEntry;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::sync::Arc;

pub(crate) fn real_store(rows: &[FileRow], name: &str, verify_on_open: bool) -> EntryStore {
    let path = temp_fileEntry(name, &parquet_bytes(rows, 3));
    let decoder = Arc::new(
        ParquetDecoder::new(headerEntry(), Arc::new(compute_checksum_parts)),
    );
    let file = LazyIndexFile::new(
        path,
        decoder.clone(),
        OpenOptions {
            verify: verify_on_open,
            ..OpenOptions::default()
        },
    );
    EntryStore::new(
        headerEntry(),
        Some(Arc::new(file)),
        Arc::new(PayloadChecksums::new(decoder)),
    )
}
