#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::call_embedding::CallEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::log_embedding::LogEmbedding;
use std::option::Option;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockLauncherEmbedding {
    pub(crate) calls: Mutex<Vec<CallEmbedding>>,
    pub(crate) fail: Option<String>,
    pub(crate) log: LogEmbedding,
}
