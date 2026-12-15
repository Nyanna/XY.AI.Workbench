use crate::a::col_change_stamp::COL_CHANGE_STAMP;
use crate::a::col_char_end::COL_CHAR_END;
use crate::a::col_char_start::COL_CHAR_START;
use crate::a::col_checksum::COL_CHECKSUM;
use crate::a::col_entry_id::COL_ENTRY_ID;
use crate::a::col_meta_extension::COL_META_EXTENSION;
use crate::a::col_target_file::COL_TARGET_FILE;
use crate::a::col_vector::COL_VECTOR;
use crate::b::format_error::FormatError;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::mismatch::Mismatch;
use arrow::datatypes::DataType;
use arrow::datatypes::Field;
use arrow::datatypes::Schema;
use std::convert::Into;
use std::convert::TryFrom;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use arrow::datatypes::DataType::Float16;
use crate::b::format_error::FormatError::SchemaIncompatible;

pub(crate) fn column_schema(dimension: usize) -> Result<Schema, FormatError> {
    let size = i32::try_from(dimension)
        .ok()
        .filter(|&n| n > 0)
        .ok_or_else(|| dimension_error(dimension))?;
    let item = Field::new("item", Float16, false);
    Ok(
        Schema::new(
            vec![
                Field::new(COL_ENTRY_ID, DataType::UInt64, false),
                Field::new(COL_CHANGE_STAMP, DataType::UInt64, false),
                Field::new(COL_VECTOR, DataType::FixedSizeList(item.into(), size),
                false,), Field::new(COL_TARGET_FILE, DataType::Utf8, false),
                Field::new(COL_CHAR_START, DataType::UInt64, false),
                Field::new(COL_CHAR_END, DataType::UInt64, false),
                Field::new(COL_CHECKSUM, DataType::UInt64, false),
                Field::new(COL_META_EXTENSION, DataType::Binary, false),
            ],
        ),
    )
}

pub(crate) const EXPECTED_VECTOR_DIMENSION: &str = "1..=2147483647";

pub(crate) fn dimension_error(dimension: usize) -> FormatError {
    SchemaIncompatible {
        mismatches: vec![
            Mismatch::new(KEY_DIMENSION, EXPECTED_VECTOR_DIMENSION, & dimension
            .to_string(),)
        ],
    }
}

#[cfg(test)]
#[path = "test/column_schema.rs"]
mod tests;
