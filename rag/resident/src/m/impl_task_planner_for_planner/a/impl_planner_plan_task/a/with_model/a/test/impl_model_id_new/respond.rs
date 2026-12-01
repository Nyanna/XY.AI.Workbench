#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;

pub(crate) type Respond = Box<dyn Fn(&Data, usize) -> Reply + Send + Sync>;
