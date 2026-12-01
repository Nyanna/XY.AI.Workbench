use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::a::lane_kind::LaneKind;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding_fn::envEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::gpu_err::gpu_err;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::pn_embedding::pnEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reservation_fn::reservation;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::result::result;
use crate::i::write_embeddings_gpu::write_embeddings_gpu::write_embeddings_gpu;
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
            DType::F32,
            &reservation(64),
        ),
    );
    assert!(matches!(err, OutputError::Lane(LaneError::Record(_))));
    let cpu_lane = Lane::new(
        LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu),
        None,
    );
    let err = gpu_err(
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &cpu_lane,
            &result(1, 4),
            &pnEmbedding(Normalization::None, 4),
            DType::F32,
            &reservation(64),
        ),
    );
    assert_eq!(err, OutputError::Lane(LaneError::NoStreamBackend));
}
