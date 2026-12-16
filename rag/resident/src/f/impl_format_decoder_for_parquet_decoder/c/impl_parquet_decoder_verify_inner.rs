use crate::c::decode_error::DecodeError::Checksum;
use crate::c::decode_error::DecodeError::Data;
use crate::a::col_change_stamp::COL_CHANGE_STAMP;
use crate::a::col_char_end::COL_CHAR_END;
use crate::a::col_char_start::COL_CHAR_START;
use crate::a::col_checksum::COL_CHECKSUM;
use crate::a::col_entry_id::COL_ENTRY_ID;
use crate::a::col_meta_extension::COL_META_EXTENSION;
use crate::a::col_target_file::COL_TARGET_FILE;
use crate::a::col_vector::COL_VECTOR;
use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::f::impl_format_decoder_for_parquet_decoder::a::vector_column::VectorColumn;
use crate::d::batch_error::batch_error;
use crate::d::column::column;
use crate::b::extend_checksum::extend_checksum;
use crate::f::impl_format_decoder_for_parquet_decoder::a::group_rows::group_rows;
use crate::e::load_header::load_header::load_header;
use crate::d::open_reader::open_reader::open_reader;
use crate::d::root_indices::root_indices;
use crate::f::impl_format_decoder_for_parquet_decoder::b::total_rows::total_rows;
use arrow::array::BinaryArray;
use arrow::array::StringArray;
use arrow::array::UInt64Array;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl ParquetDecoder {
    pub(crate) fn verify_inner(
        &self,
        bytes: &[u8],
        info: &FileInfo,
    ) -> Result<(), DecodeError> {
        let (meta, header) = load_header(bytes)?;
        let counts = group_rows(meta.metadata())?;
        let declared = total_rows(&counts)?;
        if declared != info.rows {
            return Err(
                Data(
                    format!("row groups hold {declared} rows, expected {}", info.rows),
                ),
            );
        }
        let roots = root_indices(
            &meta,
            &[
                COL_ENTRY_ID,
                COL_CHANGE_STAMP,
                COL_VECTOR,
                COL_TARGET_FILE,
                COL_CHAR_START,
                COL_CHAR_END,
                COL_CHECKSUM,
                COL_META_EXTENSION,
            ],
        )?;
        let mut row = 0u64;
        let mut previous: Option<u64> = None;
        let mut buffer = Vec::with_capacity(self.expected.vector_bytes());
        for (group, &count) in counts.iter().enumerate() {
            let group_first = row;
            let reader = open_reader(bytes, &meta, vec![group], &roots)?;
            for batch in reader {
                let batch = batch.map_err(batch_error)?;
                let ids = column::<UInt64Array>(&batch, COL_ENTRY_ID)?;
                let stamps = column::<UInt64Array>(&batch, COL_CHANGE_STAMP)?;
                let vector = VectorColumn::new(&batch, self.expected.dimension)?;
                let files = column::<StringArray>(&batch, COL_TARGET_FILE)?;
                let starts = column::<UInt64Array>(&batch, COL_CHAR_START)?;
                let ends = column::<UInt64Array>(&batch, COL_CHAR_END)?;
                let sums = column::<UInt64Array>(&batch, COL_CHECKSUM)?;
                let extensions = column::<BinaryArray>(&batch, COL_META_EXTENSION)?;
                for i in 0..batch.num_rows() {
                    let id = ids.value(i);
                    let stamp = stamps.value(i);
                    buffer.clear();
                    vector.append(i, &mut buffer)?;
                    if let Some(prev) = previous {
                        if id <= prev {
                            return Err(
                                Data(
                                    format!(
                                        "entry ids not strictly ascending at row {row}: {id} after {prev}"
                                    ),
                                ),
                            );
                        }
                    }
                    previous = Some(id);
                    if stamp == 0 || stamp > header.max_stamp {
                        return Err(
                            Data(
                                format!(
                                    "change stamp {stamp} at row {row} outside 1..={}", header
                                    .max_stamp
                                ),
                            ),
                        );
                    }
                    let stored = sums.value(i);
                    let computed = extend_checksum(
                        (self
                            .checksum)(
                            &buffer,
                            files.value(i),
                            starts.value(i),
                            ends.value(i),
                        ),
                        extensions.value(i),
                    );
                    if stored != computed {
                        return Err(Checksum {
                            row,
                            entry_id: id,
                            stored,
                            computed,
                        });
                    }
                    row += 1;
                }
            }
            if row - group_first != count {
                return Err(
                    Data(
                        format!(
                            "row group {group} holds {} rows, declared {count}", row -
                            group_first
                        ),
                    ),
                );
            }
        }
        Ok(())
    }
}
