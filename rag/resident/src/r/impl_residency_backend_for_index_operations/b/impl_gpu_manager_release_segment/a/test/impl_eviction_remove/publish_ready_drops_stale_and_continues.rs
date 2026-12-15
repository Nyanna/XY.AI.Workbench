use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::vec::Vec;

#[test]
fn publish_ready_drops_stale_and_continues() {
    let s = storeManifest();
    let (e1, _c1) = Event::mock();
    let (e2, _c2) = Event::mock();
    let stale = Manifest::from_parts(0, Vec::new(), Vec::new());
    s.stage(stale, e1.clone());
    s.stage(next_of(&s, vec![specManifest(1, 0, 10, 0)]), e2.clone());
    let (done, ctl) = Event::mock();
    ctl.complete();
    let s2 = storeManifest();
    s2.stage(Manifest::from_parts(0, Vec::new(), Vec::new()), done.clone());
    s2.stage(next_of(&s2, vec![specManifest(1, 0, 10, 0)]), done);
    assert_eq!(s2.publish_ready(), 1);
    assert_eq!(s2.staged_count(), 0);
    assert_eq!(s2.current().generation(), 1);
    assert_eq!(s.staged_count(), 2);
}
