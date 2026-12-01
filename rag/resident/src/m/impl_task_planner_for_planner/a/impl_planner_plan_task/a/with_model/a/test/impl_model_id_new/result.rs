use crate::a::lib_tensor::LibTensor;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::tensor_of::tensor_of;

pub(crate) fn result(n: usize, dim: usize) -> LibTensor {
    tensor_of(candle_core::DType::F32, &[n, dim])
}
