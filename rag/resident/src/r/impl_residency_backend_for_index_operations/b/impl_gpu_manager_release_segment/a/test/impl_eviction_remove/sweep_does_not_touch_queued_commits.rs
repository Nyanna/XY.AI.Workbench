use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::set_expiry::set_expiry;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::time::Duration;

#[test]
fn sweep_does_not_touch_queued_commits() {
    let w = writerSegment(4);
    set_expiry(&w, Duration::ZERO, Duration::ZERO);
    let res = w.reserve(erefSegment(1), 1, None).unwrap();
    let (ev, ctl) = Event::mock();
    w.commit_deferred(&res, ev).unwrap();
    w.reserve(erefSegment(2), 1, None).unwrap();
    w.reserve(erefSegment(3), 1, None).unwrap();
    ctl.complete();
    assert_eq!(w.drain(), 1);
    assert!(w.states().is_valid(res.slot));
}
