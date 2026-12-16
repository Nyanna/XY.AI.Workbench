use crate::a::access_error::AccessError;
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
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_with_embedding::env_withEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::gpu_err::gpu_err;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reservation_fn::reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::a::write_runs::a::write_embeddings_gpu::write_embeddings_gpu;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::convert::Into;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn gpu_launch_failure_becomes_a_memory_error_without_event() {
    let e = env_withEmbedding(Gpu(0), true, None, Some("launch refused"));
    let err = gpu_err(
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &e.lane(),
            &result(2, 4),
            &pnEmbedding(Normalization::None, 4),
            DTypeD::F32,
            &reservation(64),
        ),
    );
    assert_eq!(err, OutputError::Memory(AccessError::Backend("launch refused".into())));
    assert_eq!(* e.log.lock().unwrap(), vec!["launch"]);
}
