use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;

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
