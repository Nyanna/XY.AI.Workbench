use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::b::follow_up::FollowUp;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::assert_send_addons::assert_sendAddons;
use crate::i::cascade::cascade;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_item::num_item;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_queue::num_queue;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use tokio::runtime::Builder;
use tokio::test;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Num;

#[tokio::test]
async fn cascade_iterates_until_next_returns_none() {
    let q = num_queue();
    let fut = cascade(
        &q,
        num_item(0),
        |r| match r {
            Ok(Num(n)) if *n < 3 => Some(num_item(*n + 1)),
            _ => None,
        },
    );
    assert_sendAddons(&fut);
    let handles = fut.await.unwrap();
    assert_eq!(handles.len(), 4);
    for (i, h) in handles.iter().enumerate() {
        assert!(matches!(h.result(), Some(Ok(Out::Num(n))) if * n == i as u32));
    }
}
