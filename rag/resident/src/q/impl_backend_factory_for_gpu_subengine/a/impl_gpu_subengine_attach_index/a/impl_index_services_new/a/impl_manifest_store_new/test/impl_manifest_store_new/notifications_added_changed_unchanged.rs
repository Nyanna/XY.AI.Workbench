use crate::b::change_event::ChangeEvent;
use crate::a::change_kind::ChangeKind;
use crate::a::generation::Generation;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::subscriber::Subscriber;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn notifications_added_changed_unchanged() {
    let s = storeManifest();
    let sub = s.subscribe();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    let ev: Vec<ChangeEvent> = std::iter::from_fn(|| sub.try_recv()).collect();
    assert_eq!(ev.len(), 2);
    assert_eq!(ev[0].kind, ChangeKind::Added);
    assert_eq!(ev[0].segment_id, SegmentId(1));
    assert_eq!(ev[1].segment_id, SegmentId(2));
    assert!(ev.iter().all(| e | e.manifest_generation == 1));
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 3), specManifest(3, 20, 10, 0)]);
    let ev: Vec<ChangeEvent> = std::iter::from_fn(|| sub.try_recv()).collect();
    assert_eq!(
        ev, vec![ChangeEvent { kind : ChangeKind::Changed, segment_id : SegmentId(2),
        segment_generation : Generation(3), manifest_generation : 2, }, ChangeEvent {
        kind : ChangeKind::Added, segment_id : SegmentId(3), segment_generation :
        Generation(0), manifest_generation : 2, },]
    );
    publish_specs(&s, vec![specManifest(3, 20, 10, 0)]);
    assert!(sub.try_recv().is_none());
}
