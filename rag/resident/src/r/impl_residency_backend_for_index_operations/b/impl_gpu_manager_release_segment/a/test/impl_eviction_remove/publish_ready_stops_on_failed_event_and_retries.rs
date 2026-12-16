use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;

#[test]
fn publish_ready_stops_on_failed_event_and_retries() {
    let s = storeManifest();
    let (e1, c1) = Event::mock();
    s.stage(next_of(&s, vec![specManifest(1, 0, 10, 0)]), e1);
    c1.fail("copy failed");
    assert_eq!(s.publish_ready(), 0);
    assert_eq!(s.staged_count(), 1);
    c1.reset();
    c1.complete();
    assert_eq!(s.publish_ready(), 1);
}
