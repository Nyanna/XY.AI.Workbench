use crate::a::addr::Addr;
use crate::a::d_type::DType;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_class::SlotClass;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::insert::insert;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_segment::viewSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_with::view_with;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::result::Result::Err;

#[test]
fn rebuild_rejects_mismatching_targets() {
    let w = writerSegment(4);
    insert(&w, 1, 1);
    insert(&w, 2, 1);
    let bad = [
        view_with(4, SlotClass::C64, 4, DType::F32),
        view_with(4, SlotClass::C32, 8, DType::F32),
        view_with(4, SlotClass::C32, 4, DType::F16),
        viewSegment(1),
    ];
    for v in bad {
        assert!(matches!(w.rebuild(v, Addr(0)), Err(WriteError::RebuildTarget)));
    }
    assert!(w.rebuild(viewSegment(2), Addr(0)).is_ok());
}
