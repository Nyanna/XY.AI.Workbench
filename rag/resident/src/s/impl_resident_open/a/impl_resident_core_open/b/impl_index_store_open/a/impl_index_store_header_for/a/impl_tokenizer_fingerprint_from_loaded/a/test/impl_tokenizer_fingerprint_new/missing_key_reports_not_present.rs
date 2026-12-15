use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::c::decode_error::DecodeError;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_model_id::KEY_MODEL_ID;
use crate::a::mismatch::Mismatch;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::format_error_fn::format_error;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_kv::write_kv;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;
use crate::b::format_error::FormatError::SchemaIncompatible;

#[test]
fn missing_key_reports_not_present() {
    let kv: Vec<_> = headerParquet(5)
        .to_kv()
        .into_iter()
        .filter(|(k, _)| k != KEY_MODEL_ID)
        .collect();
    let bytes = write_kv(&kv, DIMParquet, &rows(2), 8);
    match format_error(decoder().read_header(&bytes).unwrap_err()) {
        SchemaIncompatible { mismatches } => {
            assert_eq!(mismatches.len(), 1);
            assert_eq!(mismatches[0].key, KEY_MODEL_ID);
            assert_eq!(mismatches[0].found, "<fehlt>");
        }
        other => panic!("{other:?}"),
    }
}
