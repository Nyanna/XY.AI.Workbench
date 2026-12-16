use crate::a::d_type_d::DTypeD;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::assert_untouched::assert_untouched;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding_fn::envEmbedding;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_err::gpu_err;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::reservation_fn::reservation;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::write_embeddings_gpu::write_embeddings_gpu;

#[test]
fn gpu_inverted_slot_range_counts_as_too_small() {
    let e = envEmbedding();
    let mut res = reservation(0);
    res.target = 200..100;
    let err = gpu_err(
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &e.lane(),
            &result(1, 4),
            &pnEmbedding(Normalization::None, 4),
            DTypeD::F32,
            &res,
        ),
    );
    assert_eq!(err, OutputError::SlotTooSmall { required : 16, available : 0 });
    assert_untouched(&e);
}
