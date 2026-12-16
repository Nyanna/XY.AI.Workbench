use crate::b::format_error::FormatError;
use crate::c::column_schema::column_schema::column_schema;
use crate::b::format_error::FormatError::ColumnSchemaMismatch;
use arrow::datatypes::DataType::FixedSizeList;
use arrow::datatypes::DataType;
use arrow::datatypes::Schema;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

pub(crate) fn check_column_schema(found: &Schema, dimension: usize) -> Result<(), FormatError> {
    let expected = column_schema(dimension)?;
    let fields_match = expected.fields().len() == found.fields().len()
        && expected
            .fields()
            .iter()
            .zip(found.fields().iter())
            .all(|(e, f)| {
                e.name() == f.name() && e.is_nullable() == f.is_nullable()
                    && data_types_match(e.data_type(), f.data_type())
            });
    if fields_match {
        Ok(())
    } else {
        Err(ColumnSchemaMismatch {
            expected: schema_text(&expected),
            found: schema_text(found),
        })
    }
}

pub(crate) fn data_type_text(data_type: &DataType) -> String {
    match data_type {
        FixedSizeList(item, size) => {
            format!(
                "FixedSizeList({}, nullable={}, size={size})", data_type_text(item
                .data_type()), item.is_nullable()
            )
        }
        other => format!("{other:?}"),
    }
}

pub(crate) fn data_types_match(expected: &DataType, found: &DataType) -> bool {
    match (expected, found) {
        (FixedSizeList(e, en), FixedSizeList(f, fn_)) => {
            en == fn_ && e.is_nullable() == f.is_nullable()
                && data_types_match(e.data_type(), f.data_type())
        }
        _ => expected == found,
    }
}

pub(crate) fn schema_text(schema: &Schema) -> String {
    schema
        .fields()
        .iter()
        .map(|f| {
            format!(
                "{}: {}, nullable={}", f.name(), data_type_text(f.data_type()), f
                .is_nullable()
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
#[path = "test/check_column_schema.rs"]
mod tests;
