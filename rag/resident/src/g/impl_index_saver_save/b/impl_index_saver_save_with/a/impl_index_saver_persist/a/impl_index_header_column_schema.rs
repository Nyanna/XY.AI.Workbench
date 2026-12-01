use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::column_schema::column_schema;
use arrow::datatypes::Schema;
use std::result::Result;

impl IndexHeader {
    pub(crate) fn column_schema(&self) -> Result<Schema, FormatError> {
        column_schema(self.dimension)
    }
}

#[cfg(test)]
#[path = "test/impl_index_header_column_schema.rs"]
mod tests;
