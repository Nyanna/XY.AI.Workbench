use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_class::SlotClass;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::insert::insert;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_segment::viewSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_with::view_with;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::result::Result::Err;

#[test]
fn rebuild_rejects_mismatching_targets() {
    let w = writerSegment(4);
    insert(&w, 1, 1);
    insert(&w, 2, 1);
    let bad = [
        view_with(4, SlotClass::C64, 4, DTypeD::F32),
        view_with(4, SlotClass::C32, 8, DTypeD::F32),
        view_with(4, SlotClass::C32, 4, DTypeD::F16),
        viewSegment(1),
    ];
    for v in bad {
        assert!(matches!(w.rebuild(v, Addr(0)), Err(WriteError::RebuildTarget)));
    }
    assert!(w.rebuild(viewSegment(2), Addr(0)).is_ok());
}
