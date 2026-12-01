#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::call_embedding::CallEmbedding;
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

#[test]
fn gpu_slot_size_is_checked_per_output_dtype() {
    let e = envEmbedding();
    let r = result(3, 4);
    let norm = pnEmbedding(Normalization::None, 4);
    for (dtype, need) in [(DType::F32, 48u64), (DType::F16, 24), (DType::BF16, 24)] {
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
