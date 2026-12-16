use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::column_schema::column_schema::column_schema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;

#[test]
fn header_column_schema_uses_dimension() {
    let h = headerIndex();
    assert_eq!(h.column_schema().unwrap(), column_schema(h.dimension()).unwrap());
}
