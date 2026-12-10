use crate::a::kernel_params::KernelParams;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::impl_gpu_manager_sync_to_vram::a::segment_entry::SegmentEntry;
use std::mem::align_of;
use std::mem::offset_of;
use std::mem::size_of;

#[test]
fn param_layout() {
    assert_eq!(size_of::< KernelParams > (), 72);
    assert_eq!(align_of::< KernelParams > (), 8);
    assert_eq!(offset_of!(KernelParams, slots_addr), 0);
    assert_eq!(offset_of!(KernelParams, segments_addr), 8);
    assert_eq!(offset_of!(KernelParams, query_addr), 16);
    assert_eq!(offset_of!(KernelParams, out_addr), 24);
    assert_eq!(offset_of!(KernelParams, completed_addr), 32);
    assert_eq!(offset_of!(KernelParams, block_ctr_addr), 40);
    assert_eq!(offset_of!(KernelParams, ring_cap), 48);
    assert_eq!(offset_of!(KernelParams, head), 52);
    assert_eq!(offset_of!(KernelParams, tail), 56);
    assert_eq!(offset_of!(KernelParams, segment_count), 60);
    assert_eq!(offset_of!(KernelParams, query_len), 64);
    assert_eq!(offset_of!(KernelParams, _reserved), 68);
    assert_eq!(size_of::< SegmentEntry > (), 40);
    assert_eq!(align_of::< SegmentEntry > (), 8);
    assert_eq!(offset_of!(SegmentEntry, base), 0);
    assert_eq!(offset_of!(SegmentEntry, lens_addr), 8);
    assert_eq!(offset_of!(SegmentEntry, stride_bytes), 16);
    assert_eq!(offset_of!(SegmentEntry, first_slot), 24);
    assert_eq!(offset_of!(SegmentEntry, slot_count), 28);
    assert_eq!(offset_of!(SegmentEntry, pad_len), 32);
    assert_eq!(offset_of!(SegmentEntry, _reserved), 36);
}
