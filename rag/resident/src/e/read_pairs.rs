use crate::c::decode_error::DecodeError;
use crate::d::batch_error::batch_error;
use crate::d::column::column;
use crate::d::open_reader::open_reader::open_reader;
use crate::d::root_indices::root_indices;
use arrow::array::UInt64Array;
use parquet::arrow::arrow_reader::ArrowReaderMetadata;
use std::iter::Extend;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn read_pairs(
    bytes: &[u8],
    meta: &ArrowReaderMetadata,
    first: &str,
    second: &str,
) -> Result<Vec<(u64, u64)>, DecodeError> {
    let roots = root_indices(meta, &[first, second])?;
    let groups: Vec<usize> = (0..meta.metadata().num_row_groups()).collect();
    let mut pairs = Vec::new();
    if groups.is_empty() {
        return Ok(pairs);
    }
    for batch in open_reader(bytes, meta, groups, &roots)? {
        let batch = batch.map_err(batch_error)?;
        let firsts = column::<UInt64Array>(&batch, first)?;
        let seconds = column::<UInt64Array>(&batch, second)?;
        pairs.extend(firsts.values().iter().copied().zip(seconds.values().iter().copied()));
    }
    Ok(pairs)
}
