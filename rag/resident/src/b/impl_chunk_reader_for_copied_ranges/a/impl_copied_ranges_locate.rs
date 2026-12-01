use crate::a::copied_ranges::CopiedRanges;
use crate::a::outside::outside;
use parquet::errors::ParquetError;
use std::convert::TryFrom;
use std::ops::Sub;
use std::result::Result::Ok;
use std::result::Result;
use tokio_util::bytes::Bytes;

impl CopiedRanges {
    pub(crate) fn locate(&self, start: u64, length: usize) -> Result<(&Bytes, usize), ParquetError> {
        let index = self.parts.partition_point(|(s, _)| *s <= start);
        let (part_start, part) = index
            .checked_sub(1)
            .and_then(|i| self.parts.get(i))
            .ok_or_else(|| outside(start, length))?;
        let offset = usize::try_from(start - part_start)
            .ok()
            .filter(|&o| o <= part.len() && length <= part.len() - o)
            .ok_or_else(|| outside(start, length))?;
        Ok((part, offset))
    }
}
