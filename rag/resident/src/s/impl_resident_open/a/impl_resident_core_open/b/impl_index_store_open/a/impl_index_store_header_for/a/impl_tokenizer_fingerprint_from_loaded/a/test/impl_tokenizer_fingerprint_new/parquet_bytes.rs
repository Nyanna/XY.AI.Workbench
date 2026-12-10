#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_entry::DIMEntry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_row::FileRow;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_entry::headerEntry;
use arrow::array::ArrayRef;
use arrow::array::BinaryArray;
use arrow::array::FixedSizeListArray;
use arrow::array::Float16Array;
use arrow::array::RecordBatch;
use arrow::array::StringArray;
use arrow::array::UInt64Array;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use half::f16;
use parquet::arrow::ArrowWriter;
use parquet::file::metadata::KeyValue;
use parquet::file::properties::WriterProperties;
use std::clone::Clone;
use std::convert::From;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn parquet_bytes(rows: &[FileRow], max_stamp: u64) -> Vec<u8> {
    let flat: Vec<f16> = rows
        .iter()
        .flat_map(|r| {
            r.vector
                .chunks(2)
                .map(|c| f16::from_le_bytes([c[0], c[1]]))
                .collect::<Vec<_>>()
        })
        .collect();
    let list = FixedSizeListArray::try_new(
            Arc::new(Field::new("item", DataType::Float16, false)),
            DIMEntry as i32,
            Arc::new(Float16Array::from(flat)),
            None,
        )
        .unwrap();
    let columns: Vec<ArrayRef> = vec![
        Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r.id))),
        Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r.stamp))),
        Arc::new(list), Arc::new(StringArray::from_iter_values(rows.iter().map(| r | r
        .source.0.as_str()),)), Arc::new(UInt64Array::from_iter_values(rows.iter().map(|
        r | r.source.1))), Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r
        .source.2))), Arc::new(UInt64Array::from_iter_values(rows.iter().map(| r | r
        .stored_checksum()),)), Arc::new(BinaryArray::from_iter_values(rows.iter().map(|
        _ | <& [u8] >::default()))),
    ];
    let schema = Arc::new(column_schema(DIMEntry).unwrap());
    let kv: Vec<KeyValue> = headerEntry()
        .with_max_stamp(max_stamp)
        .to_kv()
        .into_iter()
        .map(|(k, v)| KeyValue::new(k, v))
        .collect();
    let props = WriterProperties::builder().set_key_value_metadata(Some(kv)).build();
    let mut out = Vec::new();
    let mut writer = ArrowWriter::try_new(&mut out, schema.clone(), Some(props))
        .unwrap();
    writer.write(&RecordBatch::try_new(schema, columns).unwrap()).unwrap();
    writer.close().unwrap();
    out
}
