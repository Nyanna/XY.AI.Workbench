use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::region_manifest::regionManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;

#[test]
fn total_bytes_saturates() {
    let s = storeManifest();
    let a = SegmentSpec::variable(
        SegmentId(1),
        Generation(0),
        regionManifest(0, u64::MAX / 2 + 10, 0),
        Addr(0),
        1,
    );
    let b = SegmentSpec::variable(
        SegmentId(2),
        Generation(0),
        regionManifest(0, u64::MAX / 2 + 10, 0),
        Addr(0),
        1,
    );
    let m = s.successor(&s.current(), vec![a, b]).unwrap();
    assert_eq!(m.total_bytes(), u64::MAX);
}
