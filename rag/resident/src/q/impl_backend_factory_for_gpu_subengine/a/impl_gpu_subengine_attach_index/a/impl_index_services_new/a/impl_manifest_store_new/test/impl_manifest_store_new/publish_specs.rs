use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::next_of::next_of;
use std::mem::drop;
use std::vec::Vec;

pub(crate) fn publish_specs(store: &ManifestStore, specs: Vec<SegmentSpec>) {
    let next = next_of(store, specs);
    drop(store.publish(next).unwrap());
}
