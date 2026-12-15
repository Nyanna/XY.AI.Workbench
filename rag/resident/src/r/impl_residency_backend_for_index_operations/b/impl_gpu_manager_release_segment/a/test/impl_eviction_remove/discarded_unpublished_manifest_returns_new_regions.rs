use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::mem::drop;
use std::vec::Vec;

#[test]
fn discarded_unpublished_manifest_returns_new_regions() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let candidate = next_of(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    publish_specs(&s, Vec::new());
    assert!(s.publish(candidate.clone()).is_err());
    drop(candidate);
    let got = s.reclaim();
    assert!(got.contains(& regionManifest(10, 10, 0)));
}
