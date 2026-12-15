use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::info_for::info_for;

pub(crate) fn verify_error(bytes: &[u8], rows: u64) -> DecodeError {
    decoder().verify_inner(bytes, &info_for(rows)).unwrap_err()
}
