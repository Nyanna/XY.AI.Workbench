use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::a::key_hash_algorithm::KEY_HASH_ALGORITHM;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::checksum_of::checksum_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_file_parquet::write_fileParquet;
use std::sync::Arc;

#[test]
fn hash_algorithm_difference_is_a_binding_error() {
    let mut expected = headerParquet(0);
    expected.hash_algorithm = HashAlgorithm::Fast128;
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    let bytes = write_fileParquet(2, &rows(2), 4);
    assert!(d.read_info(& bytes).unwrap_err().contains(KEY_HASH_ALGORITHM));
}
