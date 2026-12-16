use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding_fn::envEmbedding;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::register_write_kernel;
use std::result::Result::Err;

#[test]
fn register_write_kernel_rejects_a_second_registration() {
    let e = envEmbedding();
    assert!(
        matches!(register_write_kernel(& e.register), Err(KernelError::Unavailable(_)))
    );
}
