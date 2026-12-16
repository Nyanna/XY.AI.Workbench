use crate::d::event::Event;
use crate::j::lease_manifest::LeaseManifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::vec::Vec;

#[test]
fn completed_marker_is_not_stored() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let (marker, ctl) = Event::mock();
    ctl.complete();
    s.lease().register_completion(&marker);
    ctl.reset();
    publish_specs(&s, Vec::new());
    assert_eq!(s.reclaim().len(), 1);
}
