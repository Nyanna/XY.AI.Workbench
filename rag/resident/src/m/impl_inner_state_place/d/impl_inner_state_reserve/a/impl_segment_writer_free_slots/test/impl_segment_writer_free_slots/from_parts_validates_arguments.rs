use crate::a::addr::Addr;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_segment::viewSegment;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn from_parts_validates_arguments() {
    let v = viewSegment(4);
    let states = Arc::new(SlotStates::new(&v));
    let assignment = Arc::new(SlotAssignment::fixed(&v, Addr(0)).unwrap());
    let err = SegmentWriter::from_parts(v, states.clone(), assignment.clone(), 5, 1)
        .err();
    assert_eq!(
        err, Some(WriteError::Slot(SlotError::SlotOutOfRange { slot : 5, count : 4 }))
    );
    assert!(
        matches!(SegmentWriter::from_parts(v, states.clone(), assignment.clone(), 0, 0),
        Err(WriteError::Slot(_)))
    );
    let other = viewSegment(8);
    let other_states = Arc::new(SlotStates::new(&other));
    assert!(
        matches!(SegmentWriter::from_parts(v, other_states, assignment.clone(), 0, 1),
        Err(WriteError::Slot(SlotError::SlotOutOfRange { .. })))
    );
    assert!(SegmentWriter::from_parts(v, states, assignment, 4, 1).is_ok());
}
