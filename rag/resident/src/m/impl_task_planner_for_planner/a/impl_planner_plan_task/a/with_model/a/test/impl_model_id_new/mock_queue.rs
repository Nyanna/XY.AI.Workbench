#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::respond::Respond;
use crate::a::task_params::TaskParams;
use std::option::Option;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockQueue {
    pub(crate) respond: Respond,
    pub(crate) fail_at: Option<usize>,
    pub(crate) log: Mutex<Vec<(Data, TaskParams)>>,
}
