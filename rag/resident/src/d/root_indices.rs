use crate::c::decode_error::DecodeError;
use crate::c::decode_error::DecodeError::Data;
use parquet::arrow::arrow_reader::ArrowReaderMetadata;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn root_indices(meta: &ArrowReaderMetadata, names: &[&str]) -> Result<Vec<usize>, DecodeError> {
    let fields = meta.parquet_schema().root_schema().get_fields();
    names
        .iter()
        .map(|name| {
            fields
                .iter()
                .position(|field| field.name() == *name)
                .ok_or_else(|| Data(format!("missing column {name}")))
        })
        .collect()
}
