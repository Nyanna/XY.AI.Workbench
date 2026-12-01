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
fn zero_buffer_behaves_like_one() {
    let s = ManifestStore::new(StoreConfig {
        subscriber_buffer: 0,
    });
    let sub = s.subscribe();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    assert!(sub.try_recv().is_some());
}
