use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::a::stamp_counter::StampCounter;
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
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn lazy_index_file_resumes_stamps_above_both_maxima() {
    let data = rows(7);
    let path = write_tempParquet("stamps_low", &write_fileParquet(3, &data, 4));
    let file = openParquet(&path, decoder(), true, false);
    assert_eq!(file.stamp_counter().unwrap().max_raw(), Some(7));
    let _ = std::fs::remove_file(path);
    let path = write_tempParquet("stamps_high", &write_fileParquet(20, &data, 4));
    let file = openParquet(&path, decoder(), true, false);
    assert_eq!(file.stamp_counter().unwrap().max_raw(), Some(20));
    let _ = std::fs::remove_file(path);
    let path = write_tempParquet("stamps_empty", &write_fileParquet(0, &[], 4));
    let file = openParquet(&path, decoder(), true, true);
    file.ensure_open().unwrap();
    assert_eq!(file.stamp_counter().unwrap().max_raw(), None);
    let _ = std::fs::remove_file(path);
}
