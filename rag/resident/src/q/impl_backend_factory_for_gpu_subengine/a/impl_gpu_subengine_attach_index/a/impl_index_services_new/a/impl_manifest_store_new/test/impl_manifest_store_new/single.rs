use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::chain_hit::chainHit;
use std::vec::Vec;

pub(crate) fn single(specs: Vec<SegmentSpec>) -> Manifest {
    chainHit(vec![specs]).remove(0)
}
