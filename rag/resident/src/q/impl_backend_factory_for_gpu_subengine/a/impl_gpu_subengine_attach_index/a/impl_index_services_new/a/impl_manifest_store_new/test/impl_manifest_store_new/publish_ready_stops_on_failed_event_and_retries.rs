use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::mock_event_control::MockEventControl;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;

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
