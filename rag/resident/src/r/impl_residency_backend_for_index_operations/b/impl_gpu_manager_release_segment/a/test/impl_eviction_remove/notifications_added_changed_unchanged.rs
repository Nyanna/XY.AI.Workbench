use crate::b::change_event::ChangeEvent;
use crate::a::change_kind::ChangeKind;
use crate::a::generation::Generation;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::subscriber::Subscriber;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::iter::Iterator;
use std::iter::from_fn;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn notifications_added_changed_unchanged() {
    let s = storeManifest();
    let sub = s.subscribe();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    let ev: Vec<ChangeEvent> = from_fn(|| sub.try_recv()).collect();
    assert_eq!(ev.len(), 2);
    assert_eq!(ev[0].kind, ChangeKind::Added);
    assert_eq!(ev[0].segment_id, SegmentId(1));
    assert_eq!(ev[1].segment_id, SegmentId(2));
    assert!(ev.iter().all(| e | e.manifest_generation == 1));
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 3), specManifest(3, 20, 10, 0)]);
    let ev: Vec<ChangeEvent> = from_fn(|| sub.try_recv()).collect();
    assert_eq!(
        ev, vec![ChangeEvent { kind : ChangeKind::Changed, segment_id : SegmentId(2),
        segment_generation : Generation(3), manifest_generation : 2, }, ChangeEvent {
        kind : ChangeKind::Added, segment_id : SegmentId(3), segment_generation :
        Generation(0), manifest_generation : 2, },]
    );
    publish_specs(&s, vec![specManifest(3, 20, 10, 0)]);
    assert!(sub.try_recv().is_none());
}
