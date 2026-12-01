use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::column_schema::column_schema;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::header_index::headerIndex;

#[test]
fn header_column_schema_uses_dimension() {
    let h = headerIndex();
    assert_eq!(h.column_schema().unwrap(), column_schema(h.dimension()).unwrap());
}
