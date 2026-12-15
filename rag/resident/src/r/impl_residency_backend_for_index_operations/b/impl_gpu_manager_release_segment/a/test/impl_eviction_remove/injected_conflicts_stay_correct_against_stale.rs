use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::result::Result::Err;
use std::vec::Vec;

#[test]
fn injected_conflicts_stay_correct_against_stale() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    s.inject_swap_conflicts(2);
    let stale = Manifest::from_parts(1, Vec::new(), Vec::new());
    assert!(
        matches!(s.publish(stale), Err(ManifestError::StaleGeneration { current : 1, got
        : 1 }))
    );
    let ok = next_of(&s, Vec::new());
    assert!(s.publish(ok).is_ok());
    assert!(s.swap_retries() >= 2);
}
