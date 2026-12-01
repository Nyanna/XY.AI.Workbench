use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use std::convert::TryFrom;
use std::vec::Vec;

impl SegmentTable {
    /// Little endian: header `epoch u64, count u32, reserved u32`, then per segment
    /// `arena_id u32, generation u32, offset u64, len u64`. The generation is stored modulo 2^32.
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.encoded_len());
        out.extend_from_slice(&self.epoch.to_le_bytes());
        let count = u32::try_from(self.segments.len()).unwrap_or(u32::MAX);
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        for r in &self.segments {
            out.extend_from_slice(&r.arena().id().to_le_bytes());
            out.extend_from_slice(&(r.generation().0 as u32).to_le_bytes());
            out.extend_from_slice(&r.offset().to_le_bytes());
            out.extend_from_slice(&r.len().to_le_bytes());
        }
        out
    }
}

#[cfg(test)]
#[path = "test/impl_segment_table_encode.rs"]
mod tests;
