use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use std::convert::TryInto;
use std::mem::offset_of;
use std::ops::Fn;
use std::ops::Index;

pub(crate) fn entry_from_bytes(b: &[u8]) -> SegmentEntry {
    let u64_at = |at: usize| u64::from_ne_bytes(b[at..at + 8].try_into().unwrap());
    let u32_at = |at: usize| u32::from_ne_bytes(b[at..at + 4].try_into().unwrap());
    SegmentEntry {
        base: u64_at(offset_of!(SegmentEntry, base)),
        lens_addr: u64_at(offset_of!(SegmentEntry, lens_addr)),
        stride_bytes: u64_at(offset_of!(SegmentEntry, stride_bytes)),
        first_slot: u32_at(offset_of!(SegmentEntry, first_slot)),
        slot_count: u32_at(offset_of!(SegmentEntry, slot_count)),
        pad_len: u32_at(offset_of!(SegmentEntry, pad_len)),
        _reserved: u32_at(offset_of!(SegmentEntry, _reserved)),
    }
}
