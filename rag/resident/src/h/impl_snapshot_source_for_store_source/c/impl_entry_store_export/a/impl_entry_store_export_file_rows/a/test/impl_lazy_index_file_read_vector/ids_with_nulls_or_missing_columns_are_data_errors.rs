#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::dim_parquet::DIMParquet;
use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::assert_data::assert_data;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::columns::columns;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::info_for::info_for;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_parts::write_parts;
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
