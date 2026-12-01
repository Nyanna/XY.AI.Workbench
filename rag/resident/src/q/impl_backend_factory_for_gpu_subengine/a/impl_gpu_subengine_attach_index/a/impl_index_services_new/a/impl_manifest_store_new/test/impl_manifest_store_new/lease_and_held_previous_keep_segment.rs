use crate::j::lease_manifest::LeaseManifest;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::mem::drop;
use std::vec::Vec;

#[test]
fn lease_and_held_previous_keep_segment() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let lease = s.lease();
    let next = next_of(&s, Vec::new());
    let prev = s.publish(next).unwrap();
    drop(prev);
    assert_eq!(s.retired_count(), 0);
    drop(lease);
    assert_eq!(s.retired_count(), 1);
    publish_specs(&s, vec![specManifest(2, 50, 10, 0)]);
    let next = next_of(&s, Vec::new());
    let prev = s.publish(next).unwrap();
    assert_eq!(s.retired_count(), 1);
    drop(prev);
    assert_eq!(s.retired_count(), 2);
}
