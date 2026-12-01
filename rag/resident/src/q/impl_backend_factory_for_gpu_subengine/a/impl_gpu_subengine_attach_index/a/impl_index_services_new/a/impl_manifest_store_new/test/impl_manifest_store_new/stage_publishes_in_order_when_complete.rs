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
use std::vec::Vec;

#[test]
fn stage_publishes_in_order_when_complete() {
    let s = storeManifest();
    let (e1, c1) = Event::mock();
    let (e2, c2) = Event::mock();
    s.stage(next_of(&s, vec![specManifest(1, 0, 10, 0)]), e1);
    let m2 = Manifest::from_parts(
        2,
        vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)],
        Vec::new(),
    );
    s.stage(m2, e2);
    assert_eq!(s.staged_count(), 2);
    assert_eq!(s.publish_ready(), 0);
    c2.complete();
    assert_eq!(s.publish_ready(), 0);
    assert_eq!(s.staged_count(), 2);
    assert_eq!(s.current().generation(), 0);
    c1.complete();
    assert_eq!(s.publish_ready(), 2);
    assert_eq!(s.staged_count(), 0);
    assert_eq!(s.current().generation(), 2);
    assert_eq!(s.publish_ready(), 0);
}
