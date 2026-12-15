use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::g::enqueue::Enqueue;
use crate::a::enqueue_error::EnqueueError;
use crate::b::follow_up::FollowUp;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::i::follow_ups::follow_ups::follow_ups;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::num_item::num_item;
use std::default::Default;
use std::result::Result::Err;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;
use crate::a::task_error::TaskError::Cancelled;
use crate::a::task_error::TaskError::Failed;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Cancel;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Done;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Fail;

#[tokio::test]
async fn follow_ups_reaches_derive_for_failed_cancelled_and_empty() {
    let q = MockQueue::new(|d, _| match d {
        Data::Num(0) => Fail("boom"),
        Data::Num(1) => Cancel,
        Data::Num(n) => Done(Out::Num(*n)),
        _ => Cancel,
    });
    let failed = q.enqueue(Data::Num(0), TaskParams::default()).unwrap();
    let handles = follow_ups(
            &q,
            &failed,
            |r| match r {
                Err(Failed(e)) => {
                    assert_eq!(e, "boom");
                    vec![num_item(10)]
                }
                _ => Vec::new(),
            },
        )
        .await
        .unwrap();
    assert_eq!(handles.len(), 1);
    let cancelled = q.enqueue(Data::Num(1), TaskParams::default()).unwrap();
    let handles = follow_ups(
            &q,
            &cancelled,
            |r| match r {
                Err(Cancelled) => vec![num_item(11)],
                _ => Vec::new(),
            },
        )
        .await
        .unwrap();
    assert_eq!(handles.len(), 1);
    let before = q.logged().len();
    let none = follow_ups(&q, &failed, |_| Vec::new()).await.unwrap();
    assert!(none.is_empty());
    assert_eq!(q.logged().len(), before);
}
