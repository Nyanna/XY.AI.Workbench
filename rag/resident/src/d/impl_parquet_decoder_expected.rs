use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;

impl ParquetDecoder {
    pub(crate) fn expected(&self) -> &IndexHeader {
        &self.expected
    }
}
