use crate::b::format_error::FormatError;
use crate::e::load_header::a::check_column_schema::check_column_schema;
use crate::c::column_schema::column_schema::column_schema;

#[test]
fn check_column_schema_accepts_expected() {
    check_column_schema(&column_schema(8).unwrap(), 8).unwrap();
}
