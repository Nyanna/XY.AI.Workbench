use crate::g::kernel_register::KernelRegister;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::log_embedding::LogEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_compiler_embedding::MockCompilerEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_launcher_embedding::MockLauncherEmbedding;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

pub(crate) struct EnvEmbedding {
    pub(crate) register: KernelRegister,
    pub(crate) compiler: Arc<MockCompilerEmbedding>,
    pub(crate) launcher: MockLauncherEmbedding,
    pub(crate) log: LogEmbedding,
    pub(crate) ready: Arc<AtomicBool>,
    pub(crate) syncs: Arc<AtomicUsize>,
}
