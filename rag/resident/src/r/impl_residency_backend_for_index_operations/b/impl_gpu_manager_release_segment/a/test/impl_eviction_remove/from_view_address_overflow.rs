use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;

#[test]
fn from_view_address_overflow() {
    let view = SegmentView::new(
        regionManifest(0, 1024, 0),
        2,
        SlotClass::C32,
        4,
        DTypeD::F32,
        Generation(0),
        )
        .unwrap();
    assert!(SegmentSpec::from_view(SegmentId(1), & view, Addr(u64::MAX)).is_err());
}
