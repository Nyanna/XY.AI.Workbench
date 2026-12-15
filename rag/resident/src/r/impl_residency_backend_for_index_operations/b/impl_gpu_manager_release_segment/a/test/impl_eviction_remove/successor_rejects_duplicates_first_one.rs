use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;

#[test]
fn successor_rejects_duplicates_first_one() {
    let s = storeManifest();
    let err = s
        .successor(
            &s.current(),
            vec![
                specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0), specManifest(2, 20, 10, 0), specManifest(1, 30,
                                                                                                                10, 0),
            ],
        )
        .unwrap_err();
    assert_eq!(err, ManifestError::DuplicateSegment(SegmentId(2)));
}
