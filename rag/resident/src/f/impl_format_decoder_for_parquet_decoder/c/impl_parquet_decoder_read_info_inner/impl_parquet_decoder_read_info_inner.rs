use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::f::impl_format_decoder_for_parquet_decoder::a::group_rows::group_rows;
use crate::e::load_header::load_header::load_header;
use crate::f::impl_format_decoder_for_parquet_decoder::b::total_rows::total_rows;
use std::convert::Into;
use std::convert::TryFrom;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::decode_error::DecodeError::Data;
use crate::c::decode_error::DecodeError::Format;

impl ParquetDecoder {
    pub(crate) fn read_info_inner(&self, bytes: &[u8]) -> Result<FileInfo, DecodeError> {
        let (meta, header) = load_header(bytes)?;
        header
            .check_binding(&self.expected)
            .map_err(Format)?;
        let schema_version = u32::try_from(header.schema_version).map_err(|_| {
            Data(format!(
                "schema version {} does not fit into 32 bits",
                header.schema_version
            ))
        })?;
        let counts = group_rows(meta.metadata())?;
        let rows = total_rows(&counts)?;
        let file_rows = u64::try_from(meta.metadata().file_metadata().num_rows())
            .map_err(|_| Data("negative file row count".into()))?;
        if rows != file_rows {
            return Err(Data(format!(
                "row groups hold {rows} rows, file declares {file_rows}"
            )));
        }
        Ok(FileInfo {
            schema_version,
            model_id: header.model_id,
            model_revision: header.model_revision,
            row_groups: counts.len(),
            rows,
            stored_max_stamp: Some(header.max_stamp),
        })
    }
}
