use crate::b::compile_request::CompileRequest;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_compiler_embedding::MockCompilerEmbedding;
use crate::a::variant::Variant;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding_fn::envEmbedding;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

pub(crate) fn captured_source(dim: u32) -> CompileRequest {
    let e = envEmbedding();
    e.register
        .request(
            WRITE_KERNEL_NAME,
            DType::F32,
            Variant {
                dim: Some(dim),
                tile: None,
            },
        )
        .unwrap();
    let req = e.compiler.requests.lock().unwrap()[0].clone();
    req
}
