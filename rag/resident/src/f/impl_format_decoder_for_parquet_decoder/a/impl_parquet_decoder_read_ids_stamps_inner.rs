use crate::a::col_change_stamp::COL_CHANGE_STAMP;
use crate::a::col_entry_id::COL_ENTRY_ID;
use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::load_metadata::load_metadata;
use crate::e::read_pairs::read_pairs;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::c::decode_error::DecodeError::Data;

impl ParquetDecoder {
    pub(crate) fn read_ids_stamps_inner(
        &self,
        bytes: &[u8],
        info: &FileInfo,
    ) -> Result<Vec<(u64, u64)>, DecodeError> {
        let meta = load_metadata(bytes)?;
        let pairs = read_pairs(bytes, &meta, COL_ENTRY_ID, COL_CHANGE_STAMP)?;
        if pairs.len() as u64 != info.rows {
            return Err(Data(format!(
                "file holds {} rows, expected {}",
                pairs.len(),
                info.rows
            )));
        }
        Ok(pairs)
    }
}
