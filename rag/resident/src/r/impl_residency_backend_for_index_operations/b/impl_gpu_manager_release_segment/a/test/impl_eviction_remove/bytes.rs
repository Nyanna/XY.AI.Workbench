use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use std::clone::Clone;
use std::vec::Vec;

pub(crate) fn bytes(b: &MemBackendEmbedding) -> Vec<u8> {
    b.data.lock().unwrap().clone()
}
