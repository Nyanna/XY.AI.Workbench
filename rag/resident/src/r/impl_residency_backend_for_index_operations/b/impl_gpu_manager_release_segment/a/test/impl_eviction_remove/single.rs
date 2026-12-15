use crate::i::manifest::Manifest;
use crate::c::segment_spec::SegmentSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::chain_hit::chainHit;
use std::vec::Vec;

pub(crate) fn single(specs: Vec<SegmentSpec>) -> Manifest {
    chainHit(vec![specs]).remove(0)
}
