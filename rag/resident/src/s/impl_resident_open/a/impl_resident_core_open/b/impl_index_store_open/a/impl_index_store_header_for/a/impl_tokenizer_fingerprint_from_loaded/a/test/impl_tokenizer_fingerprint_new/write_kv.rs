use crate::b::format_error::FormatError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::columns::columns;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_parts::write_parts;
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
