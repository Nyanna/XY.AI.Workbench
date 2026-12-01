use crate::a::compiler_error::CompilerError;
use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::a::kernel_error::KernelError;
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
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_with_embedding::env_withEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::gpu_err::gpu_err;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::pn_embedding::pnEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reservation_fn::reservation;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::result::result;
use crate::i::write_embeddings_gpu::write_embeddings_gpu::write_embeddings_gpu;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn gpu_compile_error_is_passed_through() {
    let e = env_withEmbedding(
        DeviceHandle::Gpu(0),
        true,
        Some(CompilerError::Failed {
            log: "boom".into(),
        }),
        None,
    );
    let err = gpu_err(
        write_embeddings_gpu(
            &e.register,
            &e.launcher,
            &e.lane(),
            &result(1, 4),
            &pnEmbedding(Normalization::None, 4),
            DType::F32,
            &reservation(64),
        ),
    );
    assert_eq!(
        err, OutputError::Kernel(KernelError::CompileError { log : "boom".into() })
    );
    assert_untouched(&e);
}
