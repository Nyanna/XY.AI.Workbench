use crate::c::decode_error::DecodeError::Data;
use crate::a::copied_ranges::CopiedRanges;
use crate::c::decode_error::DecodeError;
use crate::a::read_batch_rows::READ_BATCH_ROWS;
use crate::d::open_reader::a::chunk_ranges::chunk_ranges;
use parquet::arrow::ProjectionMask;
use parquet::arrow::arrow_reader::ArrowReaderMetadata;
use parquet::arrow::arrow_reader::ParquetRecordBatchReader;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::errors::ParquetError;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn open_reader(
    bytes: &[u8],
    meta: &ArrowReaderMetadata,
    groups: Vec<usize>,
    roots: &[usize],
) -> Result<ParquetRecordBatchReader, DecodeError> {
    let ranges = chunk_ranges(meta.metadata(), &groups, roots, bytes.len() as u64)?;
    let source = CopiedRanges::copy(bytes, ranges)?;
    let mask = ProjectionMask::roots(meta.parquet_schema(), roots.iter().copied());
    ParquetRecordBatchReaderBuilder::new_with_metadata(source, meta.clone())
        .with_projection(mask)
        .with_row_groups(groups)
        .with_batch_size(READ_BATCH_ROWS)
        .build()
        .map_err(reader_error)
}

pub(crate) fn reader_error(e: ParquetError) -> DecodeError {
    Data(format!("unreadable row data: {e}"))
}
