use crate::b::format_error::FormatError;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::columns::columns;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_parts::write_parts;
use parquet::basic::Compression;
use std::string::String;
use std::vec::Vec;

pub(crate) fn write_kv(
    kv: &[(String, String)],
    dim: usize,
    rows: &[Row],
    group_rows: usize,
) -> Vec<u8> {
    write_parts(
        column_schema(dim).unwrap(),
        columns(rows, dim),
        kv,
        group_rows,
        Compression::UNCOMPRESSED,
    )
}
