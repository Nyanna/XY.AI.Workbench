use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_states::SlotStates;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;

#[test]
fn new_writer_is_empty() {
    let w = writerSegment(4);
    assert_eq!(w.used_slots(), 0);
    assert_eq!(w.free_slots(), 4);
    assert_eq!(w.pending_count(), 0);
    assert_eq!(w.states().valid_count(), 0);
    assert_eq!(w.view().slot_count(), 4);
}
