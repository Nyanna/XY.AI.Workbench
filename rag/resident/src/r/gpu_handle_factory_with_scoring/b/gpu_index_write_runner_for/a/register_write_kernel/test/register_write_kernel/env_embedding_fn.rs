use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::compiler_error::CompilerError;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_with_embedding::env_withEmbedding;
use std::option::Option::None;

pub(crate) fn envEmbedding() -> EnvEmbedding {
    env_withEmbedding(Gpu(0), true, None, None)
}
