use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::publish_specs::publish_specs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::region_manifest::regionManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::spec_manifest::specManifest;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::store_manifest::storeManifest;
use std::clone::Clone;
use std::mem::drop;
use std::vec::Vec;

#[test]
fn discarded_unpublished_manifest_returns_new_regions() {
    let s = storeManifest();
    publish_specs(&s, vec![specManifest(1, 0, 10, 0)]);
    let candidate = next_of(&s, vec![specManifest(1, 0, 10, 0), specManifest(2, 10, 10, 0)]);
    publish_specs(&s, Vec::new());
    assert!(s.publish(candidate.clone()).is_err());
    drop(candidate);
    let got = s.reclaim();
    assert!(got.contains(& regionManifest(10, 10, 0)));
}
