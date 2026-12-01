#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use crate::a::task_params::TaskParams;
use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::None;
use std::sync::Mutex;
use std::vec::Vec;

impl MockQueue {
    pub(crate) fn new(respond: impl Fn(&Data, usize) -> Reply + Send + Sync + 'static) -> Self {
        MockQueue {
            respond: Box::new(respond),
            fail_at: None,
            log: Mutex::new(Vec::new()),
        }
    }
}
