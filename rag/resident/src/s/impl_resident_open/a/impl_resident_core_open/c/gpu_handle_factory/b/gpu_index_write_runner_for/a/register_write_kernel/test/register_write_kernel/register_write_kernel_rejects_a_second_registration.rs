#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding_fn::envEmbedding;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::register_write_kernel;
use std::result::Result::Err;

#[test]
fn register_write_kernel_rejects_a_second_registration() {
    let e = envEmbedding();
    assert!(
        matches!(register_write_kernel(& e.register), Err(KernelError::Unavailable(_)))
    );
}
