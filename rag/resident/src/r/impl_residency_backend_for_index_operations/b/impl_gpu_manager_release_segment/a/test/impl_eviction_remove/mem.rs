use crate::c::access_region::AccessRegion;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_with::mem_with;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn mem(len: usize) -> (AccessRegion, Arc<MemBackendEmbedding>) {
    mem_with(len, None)
}
