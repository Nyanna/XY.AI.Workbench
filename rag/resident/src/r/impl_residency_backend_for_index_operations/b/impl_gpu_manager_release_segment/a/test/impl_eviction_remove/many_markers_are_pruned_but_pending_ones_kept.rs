use crate::d::event::Event;
use crate::j::lease_manifest::LeaseManifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::mem::drop;
use std::vec::Vec;

#[test]
fn many_markers_are_pruned_but_pending_ones_kept() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let (pending, pctl) = Event::mock();
    let lease = s.lease();
    lease.register_completion(&pending);
    for _ in 0..500 {
        let (m, c) = Event::mock();
        lease.register_completion(&m);
        c.complete();
    }
    drop(lease);
    publish_specs(&s, Vec::new());
    assert!(s.reclaim().is_empty());
    pctl.complete();
    assert_eq!(s.reclaim().len(), 1);
}
