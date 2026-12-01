use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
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
