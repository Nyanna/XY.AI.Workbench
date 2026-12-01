use crate::b::addon_error::AddonError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::g::enqueue::Enqueue;
use crate::a::enqueue_error::EnqueueError;
use crate::b::follow_up::FollowUp;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::i::follow_ups::follow_ups::follow_ups;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_item::num_item;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_queue::num_queue;
use std::default::Default;
use std::result::Result::Ok;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn follow_ups_passes_ok_result_to_derive() {
    let q = num_queue();
    let parent = q.enqueue(Data::Num(4), TaskParams::default()).unwrap();
    let handles = follow_ups(
            &q,
            &parent,
            |r| match r {
                Ok(Out::Num(n)) => vec![num_item(* n + 1), num_item(* n + 2)],
                _ => Vec::new(),
            },
        )
        .await
        .unwrap();
    assert_eq!(handles.len(), 2);
    assert_eq!(q.logged().len(), 3);
}
