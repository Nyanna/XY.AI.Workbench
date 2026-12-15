use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use std::option::Option::None;

pub(crate) fn insert(w: &SegmentWriter, id: u64, tokens: u32) -> SlotKernel {
    let res = w.reserve(erefSegment(id), tokens, None).expect("reserve");
    w.commit(&res, &done()).expect("commit");
    res.slot
}
