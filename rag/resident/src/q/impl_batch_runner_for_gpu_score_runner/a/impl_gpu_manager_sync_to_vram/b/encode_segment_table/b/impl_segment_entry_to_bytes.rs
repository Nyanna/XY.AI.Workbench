use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use std::ops::IndexMut;

impl SegmentEntry {
    /// Native-endian, in field order; offsets match the `repr(C)` layout.
    pub(crate) fn to_bytes(&self) -> [u8; SegmentEntry::BYTES] {
        let mut out = [0u8; SegmentEntry::BYTES];
        out[0..8].copy_from_slice(&self.base.to_ne_bytes());
        out[8..16].copy_from_slice(&self.lens_addr.to_ne_bytes());
        out[16..24].copy_from_slice(&self.stride_bytes.to_ne_bytes());
        out[24..28].copy_from_slice(&self.first_slot.to_ne_bytes());
        out[28..32].copy_from_slice(&self.slot_count.to_ne_bytes());
        out[32..36].copy_from_slice(&self.pad_len.to_ne_bytes());
        out[36..40].copy_from_slice(&self._reserved.to_ne_bytes());
        out
    }
}
