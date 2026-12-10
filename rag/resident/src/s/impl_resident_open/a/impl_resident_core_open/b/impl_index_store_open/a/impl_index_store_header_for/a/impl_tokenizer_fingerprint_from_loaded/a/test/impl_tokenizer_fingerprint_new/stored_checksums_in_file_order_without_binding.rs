use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::checksum_of::checksum_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::convert::Into;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn stored_checksums_in_file_order_without_binding() {
    let data = vec![Row::new(9, 1), Row::new(3, 2), Row::new(5, 3)];
    let bytes = write_fileParquet(3, &data, 2);
    let mut other = headerParquet(0);
    other.model_id = "another".into();
    let d = ParquetDecoder::new(other, Arc::new(checksum_of));
    assert!(d.read_info(& bytes).is_err());
    let expected: Vec<(u64, u64)> = data
        .iter()
        .map(|r| (r.id, r.stored_checksum()))
        .collect();
    assert_eq!(d.read_stored_checksums(& bytes), Ok(expected));
}
