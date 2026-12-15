use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::mismatch::Mismatch;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::format_error_fn::format_error;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_parts::write_parts;
use arrow::array::ArrayRef;
use arrow::array::UInt64Array;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use parquet::basic::Compression;
use std::cmp::PartialEq;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Index;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;
use crate::b::format_error::FormatError::SchemaIncompatible;

#[test]
fn legacy_file_lists_every_key_as_missing() {
    let schema = Schema::new(
        vec![
            Field::new("id", DataType::UInt64, false), Field::new("stamp",
            DataType::UInt64, false), Field::new("vector", DataType::Binary, false),
            Field::new("meta", DataType::Binary, false),
        ],
    );
    let cols: Vec<ArrayRef> = vec![
        Arc::new(UInt64Array::from(vec![1u64])), Arc::new(UInt64Array::from(vec![1u64])),
        Arc::new(arrow::array::BinaryArray::from_vec(vec![& b"\0\0"[..]])),
        Arc::new(arrow::array::BinaryArray::from_vec(vec![& b"m"[..]])),
    ];
    let kv: Vec<(String, String)> = [
        ("index.model_id", "m"),
        ("index.dimension", "4"),
        ("index.dtype", "F16"),
        ("index.max_stamp", "1"),
    ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let bytes = write_parts(schema, cols, &kv, 8, Compression::UNCOMPRESSED);
    let d = decoder();
    match format_error(d.read_header(&bytes).unwrap_err()) {
        SchemaIncompatible { mismatches } => {
            assert_eq!(mismatches.len(), 16);
            assert!(mismatches.iter().all(| m | m.found == "<fehlt>"));
        }
        other => panic!("{other:?}"),
    }
    let text = d.read_info(&bytes).unwrap_err();
    assert!(text.starts_with("Indexdatei nicht kompatibel:"));
    assert_eq!(text.matches("<fehlt>").count(), 16);
}
