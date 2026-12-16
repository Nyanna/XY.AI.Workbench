use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_segment::viewSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn rebuild_drops_replaced_table_and_keeps_centroids() {
    let w = writerSegment(4);
    let res = w.reserve(erefSegment(1), 1, Some(CentroidId(9))).unwrap();
    w.commit(&res, &done()).unwrap();
    let upd = w.reserve(erefSegment(1), 2, Some(CentroidId(11))).unwrap();
    w.commit(&upd, &done()).unwrap();
    let (nw, reservations) = w.rebuild(viewSegment(4), Addr(0)).unwrap();
    assert_eq!(reservations.len(), 1);
    assert_eq!(reservations[0].0, upd.slot);
    assert_eq!(reservations[0].1.centroid, Some(CentroidId(11)));
    nw.commit(&reservations[0].1, &done()).unwrap();
    assert_eq!(nw.resolve(SlotKernel(1)), None);
    assert_eq!(nw.resolve(SlotKernel(0)), Some(erefSegment(1)));
    assert_eq!(w.resolve(res.slot), Some(erefSegment(1)));
}
