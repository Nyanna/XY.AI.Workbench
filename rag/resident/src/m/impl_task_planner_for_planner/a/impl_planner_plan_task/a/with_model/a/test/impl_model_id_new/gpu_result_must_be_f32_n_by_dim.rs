use crate::a::d_type::DType;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_launcher_embedding::MockLauncherEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::assert_untouched::assert_untouched;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding_fn::envEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::gpu_err::gpu_err;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::pn_embedding::pnEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reservation_fn::reservation;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::tensor_of::tensor_of;
use crate::i::write_embeddings_gpu::write_embeddings_gpu::write_embeddings_gpu;

#[test]
fn gpu_result_must_be_f32_n_by_dim() {
    let e = envEmbedding();
    let res = reservation(1 << 20);
    let norm = pnEmbedding(Normalization::L2, 4);
    for bad in [
        tensor_of(candle_core::DType::F16, &[2, 4]),
        tensor_of(candle_core::DType::U8, &[2, 4]),
        tensor_of(candle_core::DType::F32, &[8]),
        tensor_of(candle_core::DType::F32, &[2, 5]),
        tensor_of(candle_core::DType::F32, &[1, 2, 4]),
    ] {
        let err = gpu_err(
            write_embeddings_gpu(
                &e.register,
                &e.launcher,
                &e.lane(),
                &bad,
                &norm,
                DType::F32,
                &res,
            ),
        );
        assert!(matches!(err, OutputError::InvalidResult(_)), "{err:?}");
    }
    assert_untouched(&e);
}
