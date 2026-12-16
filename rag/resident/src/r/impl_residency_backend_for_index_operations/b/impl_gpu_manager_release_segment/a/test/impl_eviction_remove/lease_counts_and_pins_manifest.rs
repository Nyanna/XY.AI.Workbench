use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::mem::drop;

#[test]
fn lease_counts_and_pins_manifest() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let l1 = s.lease();
    let l2 = s.lease();
    assert_eq!(l1.generation(), 1);
    assert_eq!(s.current().lease_count(), 2);
    publish_specs(&s, vec![specManifest(2, 10, 10, 0)]);
    assert_eq!(l1.manifest().len(), 1);
    assert_eq!(l1.manifest().segments() [0].id(), SegmentId(1));
    assert_eq!(l1.manifest().lease_count(), 2);
    assert_eq!(s.current().lease_count(), 0);
    drop(l2);
    assert_eq!(l1.manifest().lease_count(), 1);
    let held = l1.manifest().clone();
    drop(l1);
    assert_eq!(held.lease_count(), 0);
}
