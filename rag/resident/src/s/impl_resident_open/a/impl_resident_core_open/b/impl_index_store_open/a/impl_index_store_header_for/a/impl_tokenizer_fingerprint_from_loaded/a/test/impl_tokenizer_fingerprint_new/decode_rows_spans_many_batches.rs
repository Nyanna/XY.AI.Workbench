use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::a::read_batch_rows::READ_BATCH_ROWS;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::check_range_parquet::check_rangeParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn decode_rows_spans_many_batches() {
    let n = (READ_BATCH_ROWS * 2 + 100) as u64;
    let data: Vec<Row> = (1..=n).map(|i| Row::new(i, i)).collect();
    let bytes = write_fileParquet(n, &data, 3000);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    check_rangeParquet(&d, &bytes, &info, &data, 2990, 6010);
    check_rangeParquet(&d, &bytes, &info, &data, 4090, 4100);
}
