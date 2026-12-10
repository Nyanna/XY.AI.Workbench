use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::check_range_parquet::check_rangeParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::convert::Into;
use std::ops::Index;
use std::ops::IndexMut;
use std::string::String;

#[test]
fn decode_rows_metas_cover_default_and_unicode_sources() {
    let mut data = rows(3);
    data[0].file = String::new();
    data[0].start = 0;
    data[0].end = 0;
    data[1].file = "日本語/🦀\0x".into();
    data[1].start = 9;
    data[1].end = 2;
    let bytes = write_fileParquet(3, &data, 8);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    check_rangeParquet(&d, &bytes, &info, &data, 0, 3);
    let batch = d.decode_rows(&bytes, &info, 0, 3).unwrap();
    assert!(batch.metas[0].is_empty());
}
