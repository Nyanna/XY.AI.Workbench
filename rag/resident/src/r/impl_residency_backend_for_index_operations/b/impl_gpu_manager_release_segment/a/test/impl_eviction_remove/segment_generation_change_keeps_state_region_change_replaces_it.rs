use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;

#[test]
fn segment_generation_change_keeps_state_region_change_replaces_it() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    publish_specs(&s, vec![specManifest(1, 0, 10, 1)]);
    assert_eq!(s.retired_count(), 0);
    publish_specs(&s, vec![specManifest(1, 100, 10, 1)]);
    assert_eq!(s.reclaim(), vec![regionManifest(0, 10, 0)]);
}
