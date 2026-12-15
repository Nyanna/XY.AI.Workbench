use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::option::Option::Some;

#[test]
fn commit_makes_slot_visible_with_metadata() {
    let w = writerSegment(2);
    let res = w.reserve(erefSegment(1), 5, Some(CentroidId(3))).unwrap();
    w.commit(&res, &done()).unwrap();
    assert!(w.states().is_valid(res.slot));
    assert_eq!(w.assignment().lookup(res.slot), Some(erefSegment(1)));
    assert_eq!(w.assignment().slot_of_entry(erefSegment(1)), Some(res.slot));
    assert_eq!(w.resolve(res.slot), Some(erefSegment(1)));
    assert_eq!(
        w.slot_info(res.slot).unwrap(), SlotInfo { valid : true, tokens : 5, write_no :
        1, centroid : Some(CentroidId(3)), }
    );
    assert_eq!(w.pending_count(), 0);
    assert_eq!(
        w.commit(& res, & done()).err(), Some(WriteError::NotReserved { slot : res.slot
        })
    );
}
