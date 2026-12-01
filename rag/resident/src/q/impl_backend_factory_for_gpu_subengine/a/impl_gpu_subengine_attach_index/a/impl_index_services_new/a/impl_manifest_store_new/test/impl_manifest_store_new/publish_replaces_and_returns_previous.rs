use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;

#[test]
fn publish_replaces_and_returns_previous() {
    let s = storeManifest();
    let m1 = next_of(&s, vec![specManifest(1, 0, 10, 0)]);
    let prev = s.publish(m1).unwrap();
    assert_eq!(prev.generation(), 0);
    assert_eq!(s.current().generation(), 1);
    let m2 = next_of(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    let prev = s.publish(m2).unwrap();
    assert_eq!(prev.generation(), 1);
    assert_eq!(s.current().len(), 2);
}
