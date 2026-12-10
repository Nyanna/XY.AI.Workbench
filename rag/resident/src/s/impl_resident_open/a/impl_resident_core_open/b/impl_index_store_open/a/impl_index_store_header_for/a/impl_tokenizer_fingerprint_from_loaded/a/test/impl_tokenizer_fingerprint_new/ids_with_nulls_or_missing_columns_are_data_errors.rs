#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::assert_data::assert_data;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::columns::columns;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::info_for::info_for;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_parts::write_parts;
use arrow::array::ArrayRef;
use arrow::array::UInt64Array;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use parquet::basic::Compression;
use std::clone::Clone;
use std::convert::AsRef;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn ids_with_nulls_or_missing_columns_are_data_errors() {
    let mut fields: Vec<Field> = column_schema(DIMParquet)
        .unwrap()
        .fields()
        .iter()
        .map(|f| f.as_ref().clone())
        .collect();
    fields[0] = fields[0].clone().with_nullable(true);
    let mut cols = columns(&rows(2), DIMParquet);
    cols[0] = Arc::new(UInt64Array::from(vec![Some(1u64), None]));
    let bytes = write_parts(
        Schema::new(fields),
        cols,
        &headerParquet(2).to_kv(),
        8,
        Compression::UNCOMPRESSED,
    );
    assert_data(decoder().read_ids_stamps_inner(&bytes, &info_for(2)));
    let schema = Schema::new(vec![Field::new("other", DataType::UInt64, false)]);
    let cols: Vec<ArrayRef> = vec![Arc::new(UInt64Array::from(vec![1u64]))];
    let bytes = write_parts(
        schema,
        cols,
        &headerParquet(1).to_kv(),
        8,
        Compression::UNCOMPRESSED,
    );
    assert_data(decoder().read_ids_stamps_inner(&bytes, &info_for(1)));
}
