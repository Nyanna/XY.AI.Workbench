use crate::c::parquet_decoder::ParquetDecoder;
use std::sync::Arc;

pub(crate) struct PayloadChecksums {
    pub(crate) decoder: Arc<ParquetDecoder>,
}
