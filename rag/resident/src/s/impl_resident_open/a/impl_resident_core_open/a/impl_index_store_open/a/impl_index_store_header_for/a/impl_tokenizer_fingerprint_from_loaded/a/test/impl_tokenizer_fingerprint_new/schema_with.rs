use crate::b::format_error::FormatError;
use crate::c::column_schema::column_schema::column_schema;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use std::clone::Clone;
use std::convert::AsRef;
use std::iter::Iterator;
use std::ops::IndexMut;
use std::vec::Vec;

pub(crate) fn schema_with(index: usize, replacement: Field) -> Schema {
    let mut fields: Vec<Field> = column_schema(4)
        .unwrap()
        .fields()
        .iter()
        .map(|f| f.as_ref().clone())
        .collect();
    fields[index] = replacement;
    Schema::new(fields)
}
