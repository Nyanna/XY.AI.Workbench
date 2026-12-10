use crate::c::parquet_decoder::ParquetDecoder;
use crate::d::payload_checksums::PayloadChecksums;
use std::sync::Arc;

impl PayloadChecksums {
    pub(crate) fn new(decoder: Arc<ParquetDecoder>) -> Self {
        PayloadChecksums { decoder }
    }
}
