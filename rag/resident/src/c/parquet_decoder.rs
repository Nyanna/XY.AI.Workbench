use crate::a::checksum_fn::ChecksumFn;
use crate::b::index_header::IndexHeader;

pub(crate) struct ParquetDecoder {
    pub(crate) expected: IndexHeader,
    pub(crate) checksum: ChecksumFn,
}

#[cfg(test)]
#[path = "test/parquet_decoder.rs"]
mod tests;
