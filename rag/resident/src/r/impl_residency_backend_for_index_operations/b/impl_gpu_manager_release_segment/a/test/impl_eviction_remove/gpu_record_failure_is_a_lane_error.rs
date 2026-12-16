use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::a::lib_tensor::LibTensor;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding_fn::envEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::gpu_err::gpu_err;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reservation_fn::reservation;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::result::result;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::launch_index_write::a::write_runs::a::write_embeddings_gpu::write_embeddings_gpu;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::lane_kind::LaneKind::Query;
use std::option::Option::None;

#[test]
fn gpu_record_failure_is_a_lane_error() {
    let e = envEmbedding();
    let err = gpu_err(
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &e.lane_with(true),
            &result(1, 4),
            &pnEmbedding(Normalization::None, 4),
            DTypeD::F32,
            &reservation(64),
        ),
    );
    assert!(matches!(err, OutputError::Lane(LaneError::Record(_))));
    let cpu_lane = Lane::new(
        LaneConfig::preset(Query, Cpu),
        None,
    );
    let err = gpu_err(
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &cpu_lane,
            &result(1, 4),
            &pnEmbedding(Normalization::None, 4),
            DTypeD::F32,
            &reservation(64),
        ),
    );
    assert_eq!(err, OutputError::Lane(LaneError::NoStreamBackend));
}
