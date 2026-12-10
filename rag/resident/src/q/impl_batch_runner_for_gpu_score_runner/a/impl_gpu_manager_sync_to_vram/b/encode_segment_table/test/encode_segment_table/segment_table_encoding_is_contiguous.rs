use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::b::encode_segment_table::encode_segment_table::encode_segment_table;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::b::encode_segment_table::encode_segment_table::tests::entry_from_bytes::entry_from_bytes;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::b::encode_segment_table::encode_segment_table::tests::sample_entry::sample_entry;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn segment_table_encoding_is_contiguous() {
    assert!(encode_segment_table(& []).is_empty());
    let entries = [sample_entry(0), sample_entry(1), sample_entry(2)];
    let bytes = encode_segment_table(&entries);
    assert_eq!(bytes.len(), 120);
    for (i, e) in entries.iter().enumerate() {
        assert_eq!(& bytes[40 * i..40 * i + 40], & e.to_bytes() [..]);
        assert_eq!(entry_from_bytes(& bytes[40 * i..40 * i + 40]), * e);
    }
}
