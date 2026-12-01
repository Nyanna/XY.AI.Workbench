use crate::a::copied_ranges::CopiedRanges;
use parquet::errors::ParquetError;
use parquet::file::reader::ChunkReader;
use std::io::Cursor;
use std::result::Result::Ok;
use std::result::Result;
use tokio_util::bytes::Bytes;

impl ChunkReader for CopiedRanges {
    type T = Cursor<Bytes>;

    fn get_bytes(&self, start: u64, length: usize) -> Result<Bytes, ParquetError> {
        if length == 0 {
            return Ok(Bytes::new());
        }
        let (part, offset) = self.locate(start, length)?;
        Ok(part.slice(offset..offset + length))
    }

    fn get_read(&self, start: u64) -> Result<Self::T, ParquetError> {
        let (part, offset) = self.locate(start, 0)?;
        Ok(Cursor::new(part.slice(offset..)))
    }
}
