use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn successor_generation_and_order() {
    let s = storeManifest();
    let base = s.current();
    let m = s.successor(&base, vec![specManifest(2, 0, 100, 1), specManifest(1, 100, 50, 1)]).unwrap();
    assert_eq!(m.generation(), 1);
    assert_eq!(base.generation(), 0);
    assert!(base.is_empty());
    let ids: Vec<u64> = m.segments().iter().map(|x| x.id().0).collect();
    assert_eq!(ids, vec![2, 1]);
    assert_eq!(m.total_bytes(), 150);
}
