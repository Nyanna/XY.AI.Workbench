use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::option::Option::None;

#[test]
fn drain_stops_at_incomplete_head() {
    let w = writerSegment(3);
    let a = w.reserve(erefSegment(1), 1, None).unwrap();
    let b = w.reserve(erefSegment(2), 1, None).unwrap();
    let (ev_a, ctl_a) = Event::mock();
    w.commit_deferred(&a, ev_a).unwrap();
    w.commit_deferred(&b, done()).unwrap();
    assert_eq!(w.drain(), 0);
    assert!(! w.states().is_valid(b.slot));
    ctl_a.complete();
    assert_eq!(w.drain(), 2);
    assert_eq!(w.slot_info(a.slot).unwrap().write_no, 1);
    assert_eq!(w.slot_info(b.slot).unwrap().write_no, 2);
}
