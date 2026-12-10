#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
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
fn decode_rows_is_bit_exact() {
    let patterns: Vec<u16> = vec![
        0x7e01, 0x7c01, 0xfe00, 0x8000, 0x0000, 0x0001, 0x03ff, 0x7c00, 0xfc00, 0x3c00,
        0xabcd, 0x0400,
    ];
    let data: Vec<Row> = patterns
        .chunks(DIMParquet)
        .enumerate()
        .map(|(i, chunk)| {
            let mut row = Row::new(i as u64 + 1, i as u64 + 1);
            row.vector = chunk.to_vec();
            row
        })
        .collect();
    let bytes = write_fileParquet(3, &data, 2);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    check_rangeParquet(&d, &bytes, &info, &data, 0, 3);
    d.verify(&bytes, &info).unwrap();
}
