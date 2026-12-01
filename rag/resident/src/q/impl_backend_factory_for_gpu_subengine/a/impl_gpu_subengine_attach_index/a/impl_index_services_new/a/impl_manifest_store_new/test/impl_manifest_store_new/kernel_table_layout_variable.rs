use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::convert::TryInto;
use std::ops::Index;

#[test]
fn kernel_table_layout_variable() {
    let s = storeManifest();
    let m = next_of(&s, vec![specManifest(1, 0, 64, 7), specManifest(2, 64, 64, 9)]);
    let t = m.kernel_table();
    assert_eq!(t.len(), 48);
    assert_eq!(u64::from_le_bytes(t[0..8].try_into().unwrap()), 7);
    assert_eq!(u64::from_le_bytes(t[8..16].try_into().unwrap()), 0x1000);
    assert_eq!(u32::from_le_bytes(t[16..20].try_into().unwrap()), 4);
    assert_eq!(u32::from_le_bytes(t[20..24].try_into().unwrap()), 0);
    assert_eq!(u64::from_le_bytes(t[24..32].try_into().unwrap()), 9);
    assert_eq!(u64::from_le_bytes(t[32..40].try_into().unwrap()), 0x1040);
}
