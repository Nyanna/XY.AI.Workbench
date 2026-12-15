use crate::b::compile_request::CompileRequest;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_compiler_embedding::MockCompilerEmbedding;
use crate::a::variant::Variant;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding_fn::envEmbedding;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

pub(crate) fn captured_source(dim: u32) -> CompileRequest {
    let e = envEmbedding();
    e.register
        .request(
            WRITE_KERNEL_NAME,
            DTypeD::F32,
            Variant {
                dim: Some(dim),
                tile: None,
            },
        )
        .unwrap();
    let req = e.compiler.requests.lock().unwrap()[0].clone();
    req
}
