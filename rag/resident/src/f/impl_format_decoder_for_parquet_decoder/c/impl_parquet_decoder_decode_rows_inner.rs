use crate::a::col_char_end::COL_CHAR_END;
use crate::a::col_char_start::COL_CHAR_START;
use crate::a::col_meta_extension::COL_META_EXTENSION;
use crate::a::col_target_file::COL_TARGET_FILE;
use crate::a::col_vector::COL_VECTOR;
use crate::c::decode_error::DecodeError;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::a::read_batch_rows::READ_BATCH_ROWS;
use crate::a::shared_bytes::SharedBytes;
use crate::f::impl_format_decoder_for_parquet_decoder::a::vector_column::VectorColumn;
use crate::d::batch_error::batch_error;
use crate::f::impl_format_decoder_for_parquet_decoder::a::checked_add::checked_add;
use crate::d::column::column;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::f::impl_format_decoder_for_parquet_decoder::a::group_rows::group_rows;
use crate::d::load_metadata::load_metadata;
use crate::d::open_reader::open_reader::open_reader;
use crate::d::root_indices::root_indices;
use arrow::array::BinaryArray;
use arrow::array::StringArray;
use arrow::array::UInt64Array;
use std::cmp::Ord;
use std::convert::From;
use std::convert::Into;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl ParquetDecoder {
    pub(crate) fn decode_rows_inner(
        &self,
        bytes: &[u8],
        info: &FileInfo,
        start: u64,
        end: u64,
    ) -> Result<DecodedBatch, DecodeError> {
        if start > end || end > info.rows {
            return Err(
                DecodeError::Data(
                    format!("row range {start}..{end} outside of {} rows", info.rows),
                ),
            );
        }
        if start == end {
            return Ok(DecodedBatch {
                vectors: Vec::new(),
                metas: Vec::new(),
            });
        }
        let meta = load_metadata(bytes)?;
        let counts = group_rows(meta.metadata())?;
        let mut groups = Vec::new();
        let mut first_row = None;
        let mut cursor = 0u64;
        for (group, &count) in counts.iter().enumerate() {
            let group_end = checked_add(cursor, count)?;
            if group_end > start && cursor < end {
                first_row.get_or_insert(cursor);
                groups.push(group);
            }
            cursor = group_end;
        }
        let Some(mut position) = first_row.filter(|_| cursor >= end) else {
            return Err(
                DecodeError::Data(
                    format!(
                        "row range {start}..{end} outside of the {cursor} rows in the file"
                    ),
                ),
            );
        };
        let roots = root_indices(
            &meta,
            &[
                COL_VECTOR,
                COL_TARGET_FILE,
                COL_CHAR_START,
                COL_CHAR_END,
                COL_META_EXTENSION,
            ],
        )?;
        let reader = open_reader(bytes, &meta, groups, &roots)?;
        let wanted = usize::try_from(end - start)
            .map_err(|_| DecodeError::Data("row range too large".into()))?;
        let capacity = wanted.min(READ_BATCH_ROWS);
        let mut vectors = Vec::with_capacity(capacity);
        let mut metas = Vec::with_capacity(capacity);
        let mut buffer = Vec::with_capacity(self.expected.vector_bytes());
        for batch in reader {
            let batch = batch.map_err(batch_error)?;
            let rows = batch.num_rows() as u64;
            let low = position.max(start);
            let high = checked_add(position, rows)?.min(end);
            if low < high {
                let vector = VectorColumn::new(&batch, self.expected.dimension)?;
                let files = column::<StringArray>(&batch, COL_TARGET_FILE)?;
                let starts = column::<UInt64Array>(&batch, COL_CHAR_START)?;
                let ends = column::<UInt64Array>(&batch, COL_CHAR_END)?;
                let extensions = column::<BinaryArray>(&batch, COL_META_EXTENSION)?;
                for row in (low - position) as usize..(high - position) as usize {
                    buffer.clear();
                    vector.append(row, &mut buffer)?;
                    vectors.push(SharedBytes::from(buffer.as_slice()));
                    metas
                        .push(
                            SharedBytes::from(
                                encode_meta_extended(
                                    files.value(row),
                                    starts.value(row),
                                    ends.value(row),
                                    extensions.value(row),
                                ),
                            ),
                        );
                }
            }
            position = checked_add(position, rows)?;
            if position >= end {
                break;
            }
        }
        if vectors.len() != wanted {
            return Err(
                DecodeError::Data(
                    format!("decoded {} rows, expected {wanted}", vectors.len()),
                ),
            );
        }
        Ok(DecodedBatch { vectors, metas })
    }
}
