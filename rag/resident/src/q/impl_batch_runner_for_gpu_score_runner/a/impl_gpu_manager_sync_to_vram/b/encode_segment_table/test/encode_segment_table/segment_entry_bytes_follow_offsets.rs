use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::b::encode_segment_table::encode_segment_table::tests::entry_from_bytes::entry_from_bytes;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::b::encode_segment_table::encode_segment_table::tests::sample_entry::sample_entry;
use std::convert::TryInto;
use std::mem::size_of;
use std::ops::Index;

#[test]
fn segment_entry_bytes_follow_offsets() {
    assert_eq!(SegmentEntry::BYTES, size_of::< SegmentEntry > ());
    let e = sample_entry(0);
    let b = e.to_bytes();
    assert_eq!(b.len(), 40);
    assert_eq!(u64::from_ne_bytes(b[0..8].try_into().unwrap()), e.base);
    assert_eq!(u64::from_ne_bytes(b[8..16].try_into().unwrap()), e.lens_addr);
    assert_eq!(u64::from_ne_bytes(b[16..24].try_into().unwrap()), e.stride_bytes);
    assert_eq!(u32::from_ne_bytes(b[24..28].try_into().unwrap()), e.first_slot);
    assert_eq!(u32::from_ne_bytes(b[28..32].try_into().unwrap()), e.slot_count);
    assert_eq!(u32::from_ne_bytes(b[32..36].try_into().unwrap()), e.pad_len);
    assert_eq!(u32::from_ne_bytes(b[36..40].try_into().unwrap()), e._reserved);
    assert_eq!(entry_from_bytes(& b), e);
}
