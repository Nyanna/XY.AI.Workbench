use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::next_of::next_of;
use std::mem::drop;
use std::vec::Vec;

pub(crate) fn publish_specs(store: &ManifestStore, specs: Vec<SegmentSpec>) {
    let next = next_of(store, specs);
    drop(store.publish(next).unwrap());
}
