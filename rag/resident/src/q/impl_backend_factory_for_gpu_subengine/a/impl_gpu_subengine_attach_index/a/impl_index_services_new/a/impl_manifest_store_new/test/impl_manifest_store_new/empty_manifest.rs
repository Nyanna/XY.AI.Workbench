use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;

#[test]
fn empty_manifest() {
    let m = Manifest::empty();
    assert_eq!(m.generation(), 0);
    assert!(m.is_empty());
    assert_eq!(m.len(), 0);
    assert_eq!(m.total_bytes(), 0);
    assert_eq!(m.lease_count(), 0);
    assert!(m.kernel_table().is_empty());
    assert_eq!(storeManifest().current().generation(), 0);
}
