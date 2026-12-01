use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use std::vec::Vec;

/// Segment table for the kernel: the entries back to back.
pub(crate) fn encode_segment_table(entries: &[SegmentEntry]) -> Vec<u8> {
    let mut out = Vec::with_capacity(entries.len() * SegmentEntry::BYTES);
    for e in entries {
        out.extend_from_slice(&e.to_bytes());
    }
    out
}

#[cfg(test)]
#[path = "test/encode_segment_table.rs"]
mod tests;
