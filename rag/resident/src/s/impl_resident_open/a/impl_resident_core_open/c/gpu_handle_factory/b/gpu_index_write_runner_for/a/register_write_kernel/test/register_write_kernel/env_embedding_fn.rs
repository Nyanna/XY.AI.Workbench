use crate::a::compiler_error::CompilerError;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_with_embedding::env_withEmbedding;
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn envEmbedding() -> EnvEmbedding {
    env_withEmbedding(GpuHandle(0), true, None, None)
}
