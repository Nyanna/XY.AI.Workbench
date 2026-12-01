use crate::a::col_vector::COL_VECTOR;
use arrow::datatypes::Schema;
use parquet::arrow::ArrowSchemaConverter;
use parquet::schema::types::ColumnPath;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;

pub(crate) fn vector_leaf_path(schema: &Schema) -> Result<ColumnPath, String> {
    let descriptor = ArrowSchemaConverter::new()
        .convert(schema)
        .map_err(|e| format!("cannot derive parquet schema: {e}"))?;
    descriptor
        .columns()
        .iter()
        .find(|c| c.path().parts().first().map(String::as_str) == Some(COL_VECTOR))
        .map(|c| c.path().clone())
        .ok_or_else(|| format!("column {COL_VECTOR} missing in parquet schema"))
}
