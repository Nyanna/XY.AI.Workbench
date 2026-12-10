use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use std::convert::From;

pub(crate) fn sample_entry(i: u32) -> SegmentEntry {
    SegmentEntry {
        base: 0x1000 * u64::from(i + 1),
        lens_addr: 0x2000_0000 + u64::from(i),
        stride_bytes: 512 + u64::from(i),
        first_slot: 7 + i,
        slot_count: 9 + i,
        pad_len: 3 + i,
        _reserved: 0xA5A5_0000 + i,
    }
}
