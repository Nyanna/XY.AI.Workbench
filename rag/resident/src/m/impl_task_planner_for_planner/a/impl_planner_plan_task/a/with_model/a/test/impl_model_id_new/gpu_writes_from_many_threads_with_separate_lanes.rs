#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::call_embedding::CallEmbedding;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::b::event_error::EventError;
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
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::pn_embedding::pnEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reservation_fn::reservation;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::result::result;
use crate::i::write_embeddings_gpu::write_embeddings_gpu::write_embeddings_gpu;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn gpu_writes_from_many_threads_with_separate_lanes() {
    let e = Arc::new(envEmbedding());
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let e = e.clone();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    let t = write_embeddings_gpu(
                        &e.register,
                        &e.launcher,
                        &e.lane(),
                        &result(2, 4),
                        &pnEmbedding(Normalization::L2, 4),
                        DType::F16,
                        &reservation(64),
                        )
                        .unwrap();
                    t.wait().unwrap();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(e.calls().len(), 160);
}
