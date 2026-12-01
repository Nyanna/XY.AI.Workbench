use crate::a::col_checksum::COL_CHECKSUM;
use crate::a::col_entry_id::COL_ENTRY_ID;
use crate::c::decode_error::DecodeError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::guarded::guarded;
use crate::e::load_header::load_header::load_header;
use crate::e::read_pairs::read_pairs;
use std::result::Result;
use std::vec::Vec;

impl ParquetDecoder {
    pub(crate) fn read_stored_checksums(&self, bytes: &[u8]) -> Result<Vec<(u64, u64)>, DecodeError> {
        guarded(|| {
            let (meta, _) = load_header(bytes)?;
            read_pairs(bytes, &meta, COL_ENTRY_ID, COL_CHECKSUM)
        })
    }
}
