use crate::c::decode_error::DecodeError;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::assert_data::assert_data;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::clone::Clone;

#[test]
fn decode_rows_empty_and_invalid_ranges() {
    let data = rows(4);
    let bytes = write_fileParquet(4, &data, 2);
    let d = decoder();
    let info = d.read_info(&bytes).unwrap();
    assert!(d.decode_rows(& bytes, & info, 2, 2).unwrap().vectors.is_empty());
    assert!(d.decode_rows(& bytes, & info, 4, 4).unwrap().metas.is_empty());
    for (lo, hi) in [(0, 5), (3, 2), (5, 5)] {
        let text = d.decode_rows(&bytes, &info, lo, hi).err().unwrap();
        assert!(text.starts_with("invalid data:"), "{text}");
    }
    let mut lying = info.clone();
    lying.rows = 9;
    assert_data(d.decode_rows_inner(&bytes, &lying, 0, 9).map(|_| ()));
}
