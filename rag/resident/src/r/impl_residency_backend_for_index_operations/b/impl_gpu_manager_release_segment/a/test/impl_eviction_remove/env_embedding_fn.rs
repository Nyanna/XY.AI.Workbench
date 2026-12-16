use crate::a::compiler_error::CompilerError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_with_embedding::env_withEmbedding;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::option::Option::None;

pub(crate) fn envEmbedding() -> EnvEmbedding {
    env_withEmbedding(Gpu(0), true, None, None)
}
