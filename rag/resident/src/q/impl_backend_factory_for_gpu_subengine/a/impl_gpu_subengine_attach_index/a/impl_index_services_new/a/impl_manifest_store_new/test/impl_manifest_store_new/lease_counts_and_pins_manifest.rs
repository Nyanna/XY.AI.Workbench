use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::mem::drop;

#[test]
fn lease_counts_and_pins_manifest() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let l1 = s.lease();
    let l2 = s.lease();
    assert_eq!(l1.generation(), 1);
    assert_eq!(s.current().lease_count(), 2);
    publish_specs(&s, vec![specManifest(2, 10, 10, 0)]);
    assert_eq!(l1.manifest().len(), 1);
    assert_eq!(l1.manifest().segments() [0].id(), SegmentId(1));
    assert_eq!(l1.manifest().lease_count(), 2);
    assert_eq!(s.current().lease_count(), 0);
    drop(l2);
    assert_eq!(l1.manifest().lease_count(), 1);
    let held = l1.manifest().clone();
    drop(l1);
    assert_eq!(held.lease_count(), 0);
}
