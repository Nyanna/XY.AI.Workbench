use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_slot::viewSlot;

#[test]
fn states_snapshot_word_boundaries() {
    let v = viewSlot(128, 128 * 512);
    let s = SlotStates::new(&v);
    s.set_filled(SlotKernel(63), 1).unwrap();
    s.set_filled(SlotKernel(64), 1).unwrap();
    s.set_filled(SlotKernel(127), 1).unwrap();
    assert_eq!(s.snapshot_words(), vec![1u64 << 63, 1 | (1u64 << 63)]);
}
