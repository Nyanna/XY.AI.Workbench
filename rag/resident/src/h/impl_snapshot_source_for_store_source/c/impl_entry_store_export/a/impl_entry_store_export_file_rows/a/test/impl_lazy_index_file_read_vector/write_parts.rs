use arrow::array::Array;
use arrow::array::ArrayRef;
use arrow::array::RecordBatch;
use arrow::datatypes::Schema;
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::metadata::KeyValue;
use parquet::file::properties::WriterProperties;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn write_parts(
    schema: Schema,
    columns: Vec<ArrayRef>,
    kv: &[(String, String)],
    group_rows: usize,
    compression: Compression,
) -> Vec<u8> {
    let schema = Arc::new(schema);
    let props = WriterProperties::builder()
        .set_key_value_metadata(
            Some(kv.iter().map(|(k, v)| KeyValue::new(k.clone(), v.clone())).collect()),
        )
        .set_max_row_group_row_count(Some(group_rows))
        .set_compression(compression)
        .build();
    let mut out = Vec::new();
    let mut writer = ArrowWriter::try_new(&mut out, schema.clone(), Some(props))
        .unwrap();
    if columns[0].len() > 0 {
        writer.write(&RecordBatch::try_new(schema, columns).unwrap()).unwrap();
    }
    writer.close().unwrap();
    out
}
