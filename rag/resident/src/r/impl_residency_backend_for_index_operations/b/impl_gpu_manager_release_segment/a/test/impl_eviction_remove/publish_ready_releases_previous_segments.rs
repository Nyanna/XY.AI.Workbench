use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn publish_ready_releases_previous_segments() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let (e, c) = Event::mock();
    c.complete();
    s.stage(next_of(&s, Vec::new()), e);
    assert_eq!(s.publish_ready(), 1);
    assert_eq!(s.reclaim(), vec![regionManifest(0, 10, 0)]);
}
