#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::a::key_schema_version::KEY_SCHEMA_VERSION;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::checksum_of::checksum_of;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::kv_with::kv_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_kv::write_kv;
use std::convert::From;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn read_info_converts_schema_version() {
    let mut expected = headerParquet(0);
    expected.schema_version = 7;
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    let bytes = write_kv(&kv_with(KEY_SCHEMA_VERSION, "7"), DIMParquet, &rows(1), 8);
    assert_eq!(d.read_info(& bytes).unwrap().schema_version, 7);
    let big = u64::from(u32::MAX) + 1;
    let mut expected = headerParquet(0);
    expected.schema_version = big;
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    let bytes = write_kv(
        &kv_with(KEY_SCHEMA_VERSION, &big.to_string()),
        DIMParquet,
        &rows(1),
        8,
    );
    let text = d.read_info(&bytes).unwrap_err();
    assert!(text.starts_with("invalid data:"), "{text}");
}
