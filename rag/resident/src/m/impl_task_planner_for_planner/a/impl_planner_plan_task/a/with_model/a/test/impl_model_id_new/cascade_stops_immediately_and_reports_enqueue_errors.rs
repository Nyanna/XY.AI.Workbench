use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::a::enqueue_error::EnqueueError;
use crate::b::follow_up::FollowUp;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::i::cascade::cascade;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_item::num_item;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_queue::num_queue;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use tokio::runtime::Builder;
use tokio::test;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Num;

#[tokio::test]
async fn cascade_stops_immediately_and_reports_enqueue_errors() {
    let q = num_queue();
    let handles = cascade(&q, num_item(0), |_| None).await.unwrap();
    assert_eq!(handles.len(), 1);
    let q = num_queue().failing_at(2);
    let err = match cascade(
            &q,
            num_item(0),
            |r| match r {
                Ok(Num(n)) => Some(num_item(*n + 1)),
                _ => None,
            },
        )
        .await
    {
        Ok(_) => panic!("expected error"),
        Err(e) => e,
    };
    assert_eq!(err, AddonError::Enqueue(EnqueueError("full".to_string())));
    assert_eq!(q.logged().len(), 2);
}
