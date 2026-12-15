use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::b::follow_up::FollowUp;
use crate::a::task_params::TaskParams;
use std::default::Default;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Num;

pub(crate) fn num_item(n: u32) -> FollowUp<Data> {
    FollowUp {
        data: Num(n),
        params: TaskParams::default(),
    }
}
