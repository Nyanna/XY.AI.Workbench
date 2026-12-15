use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;

#[test]
fn injected_conflicts_cause_retries_but_succeed() {
    let s = storeManifest();
    s.inject_swap_conflicts(3);
    let m = next_of(&s, vec![specManifest(1, 0, 10, 0)]);
    assert!(s.publish(m).is_ok());
    assert!(s.swap_retries() >= 3);
    assert_eq!(s.current().generation(), 1);
}
