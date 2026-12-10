use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::open_parquet::openParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_temp_parquet::write_tempParquet;
use std::ops::Index;
use std::ops::IndexMut;
use std::string::ToString;

#[test]
fn lazy_index_file_rejects_duplicate_ids_and_legacy_files() {
    let mut data = rows(3);
    data[2].id = data[0].id;
    let path = write_tempParquet("dups", &write_fileParquet(5, &data, 4));
    let text = openParquet(&path, decoder(), true, false)
        .ensure_open()
        .unwrap_err()
        .to_string();
    assert!(text.contains("duplicate id"), "{text}");
    let _ = std::fs::remove_file(path);
    let path = write_tempParquet("garbage", b"not a parquet file at all");
    let text = openParquet(&path, decoder(), false, false)
        .ensure_open()
        .unwrap_err()
        .to_string();
    assert!(text.contains("unreadable file:"), "{text}");
    let _ = std::fs::remove_file(path);
}
