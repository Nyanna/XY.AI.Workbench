use crate::c::decode_error::DecodeError;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_parts::write_parts;
use arrow::array::ArrayRef;
use arrow::array::UInt64Array;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use parquet::basic::Compression;
use std::convert::From;
use std::result::Result::Err;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn stored_checksums_report_format_errors() {
    let schema = Schema::new(vec![Field::new("other", DataType::UInt64, false)]);
    let cols: Vec<ArrayRef> = vec![Arc::new(UInt64Array::from(vec![1u64]))];
    let bytes = write_parts(
        schema,
        cols,
        &headerParquet(1).to_kv(),
        8,
        Compression::UNCOMPRESSED,
    );
    assert!(
        matches!(decoder().read_stored_checksums(& bytes), Err(DecodeError::Format(_)))
    );
}
