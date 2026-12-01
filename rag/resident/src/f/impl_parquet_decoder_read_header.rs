use crate::c::decode_error::DecodeError;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::guarded::guarded;
use crate::e::load_header::load_header::load_header;
use std::result::Result;

impl ParquetDecoder {
    pub(crate) fn read_header(&self, bytes: &[u8]) -> Result<IndexHeader, DecodeError> {
        guarded(|| load_header(bytes).map(|(_, header)| header))
    }
}
