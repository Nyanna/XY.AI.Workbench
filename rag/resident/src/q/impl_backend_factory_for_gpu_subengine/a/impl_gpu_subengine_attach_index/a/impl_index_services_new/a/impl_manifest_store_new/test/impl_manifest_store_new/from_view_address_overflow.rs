use crate::a::addr::Addr;
use crate::a::d_type::DType;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::region_manifest::regionManifest;

#[test]
fn from_view_address_overflow() {
    let view = SegmentView::new(
        regionManifest(0, 1024, 0),
        2,
        SlotClass::C32,
        4,
        DType::F32,
        Generation(0),
        )
        .unwrap();
    assert!(SegmentSpec::from_view(SegmentId(1), & view, Addr(u64::MAX)).is_err());
}
