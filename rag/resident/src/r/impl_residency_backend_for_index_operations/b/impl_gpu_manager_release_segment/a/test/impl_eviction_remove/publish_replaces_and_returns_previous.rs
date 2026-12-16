use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;

#[test]
fn publish_replaces_and_returns_previous() {
    let s = storeManifest();
    let m1 = next_of(&s, vec![specManifest(1, 0, 10, 0)]);
    let prev = s.publish(m1).unwrap();
    assert_eq!(prev.generation(), 0);
    assert_eq!(s.current().generation(), 1);
    let m2 = next_of(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    let prev = s.publish(m2).unwrap();
    assert_eq!(prev.generation(), 1);
    assert_eq!(s.current().len(), 2);
}
