use crate::a::col_char_start::COL_CHAR_START;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::c::decode_error::DecodeError;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::columns::columns;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::format_error_fn::format_error;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_parts::write_parts;
use arrow::array::ArrayRef;
use arrow::array::Int64Array;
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
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn deviating_columns_fail() {
    let kv = headerParquet(5).to_kv();
    let data = rows(2);
    let good = column_schema(DIMParquet).unwrap();
    let variants: Vec<(Schema, Vec<ArrayRef>)> = vec![
        { let mut fields : Vec < Field > = good.fields().iter().map(| f | f.as_ref()
        .clone()).collect(); fields[1] = fields[1].clone().with_name("stamp");
        (Schema::new(fields), columns(& data, DIMParquet)) }, { let mut fields : Vec < Field > =
        good.fields().iter().map(| f | f.as_ref().clone()).collect(); fields[4] =
        Field::new(COL_CHAR_START, DataType::Int64, false); let mut cols = columns(&
        data, DIMParquet); cols[4] = Arc::new(Int64Array::from(vec![1i64, 2]));
        (Schema::new(fields), cols) }, { let mut fields : Vec < Field > = good.fields()
        .iter().map(| f | f.as_ref().clone()).collect(); fields[0] = fields[0].clone()
        .with_nullable(true); (Schema::new(fields), columns(& data, DIMParquet)) },
    ];
    for (schema, cols) in variants {
        let bytes = write_parts(schema, cols, &kv, 8, Compression::UNCOMPRESSED);
        assert!(
            matches!(format_error(decoder().read_header(& bytes).unwrap_err()),
            FormatError::ColumnSchemaMismatch { .. })
        );
    }
}
