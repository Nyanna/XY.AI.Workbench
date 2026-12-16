use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_bytes_table::SEGMENT_BYTESTable;
use crate::c::segment_table::SegmentTable;
use crate::a::table_header_bytes::TABLE_HEADER_BYTES;
use crate::c::table_swap_error::TableSwapError;
use crate::c::table_swap_error::TableSwapError::Decode;
use std::convert::From;
use std::convert::TryFrom;
use std::ops::Fn;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl SegmentTable {
    pub(crate) fn decode(bytes: &[u8]) -> Result<SegmentTable, TableSwapError> {
        let decode_err = |text: String| Decode(text);
        if bytes.len() < TABLE_HEADER_BYTES {
            return Err(
                decode_err(
                    format!(
                        "{} bytes is shorter than the {TABLE_HEADER_BYTES}-byte header",
                        bytes.len()
                    ),
                ),
            );
        }
        let epoch = read_u64Table(bytes, 0);
        let count = read_u32(bytes, 8);
        let reserved = read_u32(bytes, 12);
        if reserved != 0 {
            return Err(decode_err(format!("reserved header field is {reserved}")));
        }
        let expected = usize::try_from(count)
            .ok()
            .and_then(|c| c.checked_mul(SEGMENT_BYTESTable))
            .and_then(|b| b.checked_add(TABLE_HEADER_BYTES))
            .ok_or_else(|| decode_err(format!("segment count {count} overflows")))?;
        if bytes.len() != expected {
            return Err(
                decode_err(
                    format!(
                        "length {} does not match {expected} bytes for {count} segments",
                        bytes.len()
                    ),
                ),
            );
        }
        let mut segments = Vec::with_capacity(bytes.len() / SEGMENT_BYTESTable);
        for chunk in bytes[TABLE_HEADER_BYTES..].chunks_exact(SEGMENT_BYTESTable) {
            let arena_id = read_u32(chunk, 0);
            let arena = ArenaKind::from_id(arena_id)
                .ok_or_else(|| decode_err(format!("unknown arena id {arena_id}")))?;
            let generation = Generation(u64::from(read_u32(chunk, 4)));
            let region = RegionHandle::new(
                arena,
                read_u64Table(chunk, 8),
                read_u64Table(chunk, 16),
                generation,
                )
                .map_err(|e| decode_err(e.to_string()))?;
            segments.push(region);
        }
        Ok(SegmentTable { epoch, segments })
    }
}

pub(crate) fn read_u32(bytes: &[u8], at: usize) -> u32 {
    let mut buf = [0u8; 4];
    buf.copy_from_slice(&bytes[at..at + 4]);
    u32::from_le_bytes(buf)
}

pub(crate) fn read_u64Table(bytes: &[u8], at: usize) -> u64 {
    let mut buf = [0u8; 8];
    buf.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(buf)
}
