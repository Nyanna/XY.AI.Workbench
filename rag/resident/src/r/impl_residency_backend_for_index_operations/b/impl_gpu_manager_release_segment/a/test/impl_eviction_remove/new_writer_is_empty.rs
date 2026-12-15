use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_states::SlotStates;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;

#[test]
fn new_writer_is_empty() {
    let w = writerSegment(4);
    assert_eq!(w.used_slots(), 0);
    assert_eq!(w.free_slots(), 4);
    assert_eq!(w.pending_count(), 0);
    assert_eq!(w.states().valid_count(), 0);
    assert_eq!(w.view().slot_count(), 4);
}
