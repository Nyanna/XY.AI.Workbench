use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::a::store_config::StoreConfig;
use crate::c::subscriber::Subscriber;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;

#[test]
fn mixed_subscribers_are_independent() {
    let s = ManifestStore::new(StoreConfig {
        subscriber_buffer: 1,
    });
    let a = s.subscribe();
    let b = s.subscribe();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    assert_eq!(a.dropped(), 1);
    assert_eq!(b.dropped(), 1);
    assert!(a.try_recv().is_some());
    publish_specs(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0), specManifest(3, 20, 10, 0)]);
    assert_eq!(a.dropped(), 1);
    assert_eq!(b.dropped(), 2);
}
