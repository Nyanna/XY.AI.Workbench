use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::c::subscriber::Subscriber;
use crate::c::subscriber_slot::SubscriberSlot;
use crate::a::lock::lock;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::publish_specs::publish_specs;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::spec_manifest::specManifest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;
use std::mem::drop;

#[test]
fn dropped_subscriber_is_removed_silently() {
    let s = storeManifest();
    let a = s.subscribe();
    let b = s.subscribe();
    drop(a);
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    assert!(b.try_recv().is_some());
    assert_eq!(lock(& s.subscribers).len(), 1);
}
