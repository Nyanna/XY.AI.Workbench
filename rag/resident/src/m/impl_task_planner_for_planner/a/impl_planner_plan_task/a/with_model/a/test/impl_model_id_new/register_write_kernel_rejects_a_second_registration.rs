#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding_fn::envEmbedding;
use crate::i::register_write_kernel::register_write_kernel::register_write_kernel;
use std::result::Result::Err;

#[test]
fn register_write_kernel_rejects_a_second_registration() {
    let e = envEmbedding();
    assert!(
        matches!(register_write_kernel(& e.register), Err(KernelError::Unavailable(_)))
    );
}
