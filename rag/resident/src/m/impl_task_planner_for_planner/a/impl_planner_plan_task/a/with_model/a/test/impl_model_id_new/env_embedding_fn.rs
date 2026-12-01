use crate::a::compiler_error::CompilerError;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_with_embedding::env_withEmbedding;
use std::option::Option::None;

pub(crate) fn envEmbedding() -> EnvEmbedding {
    env_withEmbedding(DeviceHandle::Gpu(0), true, None, None)
}
