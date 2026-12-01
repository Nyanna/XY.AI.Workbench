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
use crate::b::write_kernel_args::WriteKernelArgs;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding_fn::envEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::pn_embedding::pnEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reservation_fn::reservation;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::result::result;
use crate::i::write_embeddings_gpu::write_embeddings_gpu::write_embeddings_gpu;
use std::sync::atomic::Ordering;

#[test]
fn gpu_normalize_flag_follows_the_normalization() {
    let e = envEmbedding();
    let res = reservation(1024);
    let r = result(1, 4);
    e.ready.store(true, Ordering::SeqCst);
    for (norm, want) in [(Normalization::None, false), (Normalization::L2, true)] {
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &e.lane(),
            &r,
            &pnEmbedding(norm, 4),
            DType::F32,
            &res,
            )
            .unwrap();
        assert_eq!(e.calls().last().unwrap().args.normalize, want);
    }
}
