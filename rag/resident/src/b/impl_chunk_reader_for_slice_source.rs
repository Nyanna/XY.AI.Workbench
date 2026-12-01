use crate::a::slice_source::SliceSource;
use crate::a::outside::outside;
use parquet::errors::ParquetError;
use parquet::file::reader::ChunkReader;
use std::convert::TryFrom;
use std::io::Cursor;
use std::result::Result::Ok;
use std::result::Result;
use tokio_util::bytes::Bytes;

impl<'a> ChunkReader for SliceSource<'a> {
    type T = Cursor<&'a [u8]>;

    fn get_bytes(&self, start: u64, length: usize) -> Result<Bytes, ParquetError> {
        let end = start.checked_add(length as u64);
        let slice = usize::try_from(start)
            .ok()
            .zip(end.and_then(|e| usize::try_from(e).ok()))
            .and_then(|(s, e)| self.0.get(s..e))
            .ok_or_else(|| outside(start, length))?;
        Ok(Bytes::copy_from_slice(slice))
    }

    fn get_read(&self, start: u64) -> Result<Self::T, ParquetError> {
        let tail = usize::try_from(start)
            .ok()
            .and_then(|s| self.0.get(s..))
            .ok_or_else(|| outside(start, 0))?;
        Ok(Cursor::new(tail))
    }
}
