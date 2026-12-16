use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::store_manifest::storeManifest;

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
