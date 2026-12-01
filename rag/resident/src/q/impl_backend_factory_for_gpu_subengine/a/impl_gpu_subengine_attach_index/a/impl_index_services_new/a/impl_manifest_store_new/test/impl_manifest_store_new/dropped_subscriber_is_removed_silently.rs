use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::c::subscriber::Subscriber;
use crate::c::subscriber_slot::SubscriberSlot;
use crate::a::lock::lock;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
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
