use crate::c::decode_error::DecodeError;
use parquet::file::metadata::ParquetMetaData;
use std::iter::Iterator;
use std::ops::Range;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::c::decode_error::DecodeError::Data;

pub(crate) fn chunk_ranges(
    meta: &ParquetMetaData,
    groups: &[usize],
    roots: &[usize],
    file_len: u64,
) -> Result<Vec<Range<u64>>, DecodeError> {
    let schema = meta.file_metadata().schema_descr();
    let mut ranges = Vec::new();
    for &group in groups {
        let columns = meta
            .row_groups()
            .get(group)
            .ok_or_else(|| Data(format!("row group {group} does not exist")))?
            .columns();
        for (leaf, column) in columns.iter().enumerate() {
            if leaf >= schema.num_columns() || !roots.contains(&schema.get_column_root_idx(leaf)) {
                continue;
            }
            let (start, length) = column.byte_range();
            let end = start
                .checked_add(length)
                .filter(|&end| end <= file_len)
                .ok_or_else(|| {
                    Data(format!("column chunk {leaf} of group {group} is outside the file"))
                })?;
            ranges.push(start..end);
        }
    }
    Ok(ranges)
}
