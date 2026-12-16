use crate::c::decode_error::DecodeError::Data;
use crate::c::decode_error::DecodeError;
use parquet::file::metadata::ParquetMetaData;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn group_rows(meta: &ParquetMetaData) -> Result<Vec<u64>, DecodeError> {
    meta.row_groups()
        .iter()
        .enumerate()
        .map(|(i, group)| {
            u64::try_from(group.num_rows())
                .map_err(|_| Data(format!("row group {i} has a negative row count")))
        })
        .collect()
}
