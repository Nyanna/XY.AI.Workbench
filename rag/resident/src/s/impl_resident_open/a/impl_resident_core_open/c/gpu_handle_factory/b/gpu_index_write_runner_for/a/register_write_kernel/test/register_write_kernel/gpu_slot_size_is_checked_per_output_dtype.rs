use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::call_embedding::CallEmbedding;
use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding_fn::envEmbedding;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_err::gpu_err;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::reservation_fn::reservation;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::write_embeddings_gpu::write_embeddings_gpu;
use crate::a::normalization::Normalization::None;

#[test]
fn gpu_slot_size_is_checked_per_output_dtype() {
    let e = envEmbedding();
    let r = result(3, 4);
    let norm = pnEmbedding(None, 4);
    for (dtype, need) in [(DTypeD::F32, 48u64), (DTypeD::F16, 24), (DTypeD::BF16, 24)] {
        let err = gpu_err(
            write_embeddings_gpu(
                &e.register,
                &e.launcher,
                &e.lane(),
                &r,
                &norm,
                dtype,
                &reservation(need - 1),
            ),
        );
        assert_eq!(
            err, OutputError::SlotTooSmall { required : need, available : need - 1 }
        );
        write_embeddings_gpu(
                &e.register,
                &e.launcher,
                &e.lane(),
                &r,
                &norm,
                dtype,
                &reservation(need),
            )
            .unwrap();
    }
    assert_eq!(e.calls().len(), 3);
}
