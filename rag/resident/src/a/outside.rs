use parquet::errors::ParquetError;
use parquet::errors::ParquetError::General;

pub(crate) fn outside(start: u64, length: usize) -> ParquetError {
    General(format!("read of {length} bytes at {start} is outside the available data"))
}
