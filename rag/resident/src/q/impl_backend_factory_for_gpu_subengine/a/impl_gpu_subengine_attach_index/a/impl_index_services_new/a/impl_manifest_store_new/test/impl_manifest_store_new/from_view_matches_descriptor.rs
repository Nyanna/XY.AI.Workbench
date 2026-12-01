use crate::a::addr::Addr;
use crate::a::d_type::DType;
use crate::b::descriptor::Descriptor;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::region_manifest::regionManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::convert::TryInto;
use std::ops::Index;

#[test]
fn from_view_matches_descriptor() {
    let view = SegmentView::new(
        regionManifest(4096, 2048, 3),
        2,
        SlotClass::C32,
        4,
        DType::F32,
        Generation(5),
        )
        .unwrap();
    let base = Addr(0x8000);
    let sp = SegmentSpec::from_view(SegmentId(3), &view, base).unwrap();
    let d = view.descriptor(base).unwrap();
    assert_eq!(sp.generation(), Generation(5));
    assert_eq!(sp.region(), view.region());
    assert_eq!(sp.start(), d.start);
    assert_eq!(sp.slot_count(), d.slot_count);
    assert_eq!(sp.slot_stride(), d.stride);
    assert_eq!(sp.bytes(), view.total_bytes());
    assert_eq!(sp.bytes(), 1024);
    let s = storeManifest();
    let t = next_of(&s, vec![sp]).kernel_table();
    assert_eq!(u64::from_le_bytes(t[0..8].try_into().unwrap()), 5);
    assert_eq!(u64::from_le_bytes(t[8..16].try_into().unwrap()), 0x8000);
    assert_eq!(u32::from_le_bytes(t[16..20].try_into().unwrap()), 2);
    assert_eq!(u32::from_le_bytes(t[20..24].try_into().unwrap()), d.stride);
}
