use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn publish_rejects_stale_and_equal() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let again = Manifest::from_parts(1, Vec::new(), Vec::new());
    assert_eq!(
        s.publish(again).unwrap_err(), ManifestError::StaleGeneration { current : 1, got
        : 1 }
    );
    let older = Manifest::from_parts(0, Vec::new(), Vec::new());
    assert_eq!(
        s.publish(older).unwrap_err(), ManifestError::StaleGeneration { current : 1, got
        : 0 }
    );
    assert_eq!(s.current().len(), 1);
}
