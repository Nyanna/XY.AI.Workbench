use crate::b::format_error::FormatError;
use crate::e::load_header::a::check_column_schema::check_column_schema;
use crate::c::column_schema::column_schema::column_schema;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use std::clone::Clone;
use std::convert::AsRef;
use std::iter::Iterator;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn check_column_schema_detects_order_and_count() {
    let base = column_schema(4).unwrap();
    let mut swapped: Vec<Field> = base
        .fields()
        .iter()
        .map(|f| f.as_ref().clone())
        .collect();
    swapped.swap(0, 1);
    assert!(
        matches!(check_column_schema(& Schema::new(swapped.clone()), 4),
        Err(FormatError::ColumnSchemaMismatch { .. }))
    );
    swapped.pop();
    assert!(
        matches!(check_column_schema(& Schema::new(swapped), 4),
        Err(FormatError::ColumnSchemaMismatch { .. }))
    );
}
