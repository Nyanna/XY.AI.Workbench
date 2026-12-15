use crate::a::copied_ranges::CopiedRanges;
use crate::c::decode_error::DecodeError;
use std::cmp::Ord;
use std::convert::Into;
use std::convert::TryFrom;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Range;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use tokio_util::bytes::Bytes;
use crate::c::decode_error::DecodeError::Data;

impl CopiedRanges {
    pub(crate) fn copy(bytes: &[u8], mut ranges: Vec<Range<u64>>) -> Result<CopiedRanges, DecodeError> {
        ranges.retain(|r| r.start < r.end);
        ranges.sort_by_key(|r| r.start);
        let mut merged: Vec<Range<u64>> = Vec::new();
        for range in ranges {
            match merged.last_mut() {
                Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                _ => merged.push(range),
            }
        }
        let parts = merged
            .into_iter()
            .map(|range| {
                let slice = usize::try_from(range.start)
                    .ok()
                    .zip(usize::try_from(range.end).ok())
                    .and_then(|(s, e)| bytes.get(s..e))
                    .ok_or_else(|| Data("column chunk is outside the file".into()))?;
                Ok((range.start, Bytes::copy_from_slice(slice)))
            })
            .collect::<Result<Vec<_>, DecodeError>>()?;
        Ok(CopiedRanges {
            file_len: bytes.len() as u64,
            parts,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_copied_ranges_copy.rs"]
mod tests;
