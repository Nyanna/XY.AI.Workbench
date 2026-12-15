use crate::d::event::Event;
use crate::j::lease_manifest::LeaseManifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_manifest::regionManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::mem::drop;
use std::vec::Vec;

#[test]
fn marker_registered_on_all_segments_and_repeatable() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    let (marker, ctl) = Event::mock();
    let lease = s.lease();
    lease.register_completion(&marker);
    lease.register_completion(&marker);
    drop(lease);
    publish_specs(&s, Vec::new());
    assert_eq!(s.retired_count(), 2);
    assert!(s.reclaim().is_empty());
    ctl.complete();
    assert_eq!(s.reclaim(), vec![regionManifest(0, 10, 0), regionManifest(10, 10, 0)]);
}
