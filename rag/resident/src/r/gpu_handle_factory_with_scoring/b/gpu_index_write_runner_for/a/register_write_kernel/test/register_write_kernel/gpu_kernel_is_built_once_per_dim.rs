use crate::b::compile_request::CompileRequest;
use crate::a::d_type_d::DTypeD;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_compiler_embedding::MockCompilerEmbedding;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding_fn::envEmbedding;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::reservation_fn::reservation;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::write_embeddings_gpu::write_embeddings_gpu;

#[test]
fn gpu_kernel_is_built_once_per_dim() {
    let e = envEmbedding();
    let res = reservation(1 << 16);
    for _ in 0..3 {
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &e.lane(),
            &result(1, 8),
            &pnEmbedding(Normalization::None, 8),
            DTypeD::F32,
            &res,
            )
            .unwrap();
    }
    write_embeddings_gpu(
        &e.register,
        &e.launcher,
        &e.lane(),
        &result(1, 16),
        &pnEmbedding(Normalization::None, 16),
        DTypeD::F32,
        &res,
        )
        .unwrap();
    assert_eq!(e.compiler.requests.lock().unwrap().len(), 2);
}
