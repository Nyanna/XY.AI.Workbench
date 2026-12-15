use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn deferred_commit_needs_drain_and_completed_event() {
    let w = writerSegment(2);
    let res = w.reserve(erefSegment(1), 2, None).unwrap();
    let (ev, ctl) = Event::mock();
    w.commit_deferred(&res, ev).unwrap();
    assert_eq!(w.pending_count(), 1);
    assert_eq!(w.drain(), 0);
    assert!(! w.states().is_valid(res.slot));
    assert_eq!(
        w.commit(& res, & done()).err(), Some(WriteError::NotReserved { slot : res.slot
        })
    );
    assert_eq!(
        w.commit_deferred(& res, done()).err(), Some(WriteError::NotReserved { slot : res
        .slot })
    );
    ctl.complete();
    assert_eq!(w.drain(), 1);
    assert!(w.states().is_valid(res.slot));
    assert_eq!(w.pending_count(), 0);
    assert_eq!(w.drain(), 0);
}
