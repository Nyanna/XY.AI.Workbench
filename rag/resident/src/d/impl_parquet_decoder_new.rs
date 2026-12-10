use crate::a::checksum_fn::ChecksumFn;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;

impl ParquetDecoder {
    pub(crate) fn new(expected: IndexHeader, checksum: ChecksumFn) -> ParquetDecoder {
        ParquetDecoder { expected, checksum }
    }
}
