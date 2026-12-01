#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::func_embedding::FuncEmbedding;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for FuncEmbedding {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.0
    }
}
