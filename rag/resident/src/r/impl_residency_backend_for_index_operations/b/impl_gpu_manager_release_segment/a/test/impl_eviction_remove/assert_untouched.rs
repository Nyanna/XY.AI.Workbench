use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::call_embedding::CallEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;

pub(crate) fn assert_untouched(env: &EnvEmbedding) {
    assert!(env.calls().is_empty());
    assert!(! env.log.lock().unwrap().contains(& "record"));
}
