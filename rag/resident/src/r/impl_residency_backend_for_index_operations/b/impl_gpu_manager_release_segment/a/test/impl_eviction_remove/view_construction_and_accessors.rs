use crate::a::d_type_d::DTypeD;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_slot::regionSlot;

#[test]
fn view_construction_and_accessors() {
    let r = regionSlot(4096, 2000);
    let v = SegmentView::new(r, 3, SlotClass::C32, 4, DTypeD::F32, Generation(9))
        .unwrap();
    assert_eq!(v.slot_bytes(), 512);
    assert_eq!(v.total_bytes(), 1536);
    assert_eq!(v.generation(), Generation(9));
    assert_eq!(v.region(), r);
    assert_eq!(v.slot_count(), 3);
    assert_eq!(v.dim(), 4);
    assert_eq!(v.dtype(), DTypeD::F32);
    assert_eq!(v.class(), SlotClass::C32);
}
