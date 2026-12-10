use crate::a::d_type::DType;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::region_slot::regionSlot;
use std::result::Result::Err;

#[test]
fn view_region_too_small_and_larger_ok() {
    let r = regionSlot(0, 1000);
    assert_eq!(
        SegmentView::new(r, 2, SlotClass::C32, 4, DType::F32, Generation(0)),
        Err(SlotError::RegionTooSmall { needed : 1024, available : 1000 })
    );
    assert!(
        SegmentView::new(regionSlot(0, 5000), 2, SlotClass::C32, 4, DType::F32,
                         Generation(0)).is_ok()
    );
    assert!(
        SegmentView::new(regionSlot(0, 0), 0, SlotClass::C32, 4, DType::F32, Generation(0))
        .is_ok()
    );
    assert_eq!(
        SegmentView::new(r, 1, SlotClass::C32, 0, DType::F32, Generation(0)),
        Err(SlotError::InvalidDimension)
    );
}
