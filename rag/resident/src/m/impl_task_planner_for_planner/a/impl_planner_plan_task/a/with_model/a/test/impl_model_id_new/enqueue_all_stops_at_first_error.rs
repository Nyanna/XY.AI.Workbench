use crate::b::addon_error::AddonError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::a::enqueue_error::EnqueueError;
use crate::b::follow_up::FollowUp;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::i::follow_ups::a::enqueue_all::enqueue_all;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_item::num_item;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_queue::num_queue;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn enqueue_all_stops_at_first_error() {
    let q = num_queue().failing_at(1);
    let err = match enqueue_all(&q, vec![num_item(1), num_item(2), num_item(3)]) {
        Ok(_) => panic!("expected error"),
        Err(e) => e,
    };
    assert_eq!(err, AddonError::Enqueue(EnqueueError("full".to_string())));
    assert_eq!(q.logged().len(), 1);
}
