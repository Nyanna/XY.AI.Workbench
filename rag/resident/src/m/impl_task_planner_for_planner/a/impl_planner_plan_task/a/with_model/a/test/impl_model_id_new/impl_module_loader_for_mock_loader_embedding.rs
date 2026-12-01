use crate::b::code_image::CodeImage;
use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::func_embedding::FuncEmbedding;
use crate::a::kernel_function::KernelFunction;
use crate::a::load_failure::LoadFailure;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_loader_embedding::MockLoaderEmbedding;
use crate::c::module_loader::ModuleLoader;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl ModuleLoader for MockLoaderEmbedding {
    fn device_capability(&self) -> Option<ComputeCapability> {
        Some(ComputeCapability::new(7, 5))
    }

    fn load(
        &self,
        _: &CodeImage,
        symbol: &str,
    ) -> Result<Arc<dyn KernelFunction>, LoadFailure> {
        Ok(Arc::new(FuncEmbedding(symbol.to_string())))
    }
}
