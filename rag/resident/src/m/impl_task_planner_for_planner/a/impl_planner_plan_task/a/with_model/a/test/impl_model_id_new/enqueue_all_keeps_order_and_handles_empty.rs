use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::b::follow_up::FollowUp;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::i::follow_ups::a::enqueue_all::enqueue_all;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_item::num_item;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_queue::num_queue;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Num;

#[test]
fn enqueue_all_keeps_order_and_handles_empty() {
    let q = num_queue();
    assert!(enqueue_all(& q, Vec::new()).unwrap().is_empty());
    let handles = enqueue_all(&q, vec![num_item(1), num_item(2), num_item(3)]).unwrap();
    assert_eq!(handles.len(), 3);
    let seen: Vec<u32> = q
        .logged()
        .iter()
        .map(|(d, _)| match d {
            Num(n) => *n,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(seen, vec![1, 2, 3]);
    for (i, h) in handles.iter().enumerate() {
        assert!(matches!(h.result(), Some(Ok(Out::Num(n))) if * n == i as u32 + 1));
    }
}
