use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::env_embedding::EnvEmbedding;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::a::lane_kind::LaneKind;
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
use std::option::Option::None;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;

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
        LaneConfig::preset(Query, CpuHandle),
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
