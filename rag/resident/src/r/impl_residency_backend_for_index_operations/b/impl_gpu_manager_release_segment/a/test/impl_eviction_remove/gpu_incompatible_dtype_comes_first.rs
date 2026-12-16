use crate::a::compiler_error::CompilerError;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::assert_untouched::assert_untouched;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_with_embedding::env_withEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::gpu_err::gpu_err;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reservation_fn::reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::tensor_of::tensor_of;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::a::write_runs::a::write_embeddings_gpu::write_embeddings_gpu;
use crate::a::device_handle::DeviceHandle::Gpu;
use candle_core::DType;
use std::option::Option::None;

#[test]
fn gpu_incompatible_dtype_comes_first() {
    let e = env_withEmbedding(Gpu(0), false, None, None);
    let res = reservation(0);
    let bad = tensor_of(DType::F16, &[2, 3]);
    for d in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        let err = gpu_err(
            write_embeddings_gpu(
                &e.register,
                &e.launcher,
                &e.lane(),
                &bad,
                &pnEmbedding(Normalization::L2, 4),
                d,
                &res,
            ),
        );
        assert_eq!(err, OutputError::Incompatible(d));
    }
    assert_untouched(&e);
}
