use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::checksum_of::checksum_of;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
use std::sync::Arc;

pub(crate) fn decoder() -> ParquetDecoder {
    ParquetDecoder::new(headerParquet(0), Arc::new(checksum_of))
}
