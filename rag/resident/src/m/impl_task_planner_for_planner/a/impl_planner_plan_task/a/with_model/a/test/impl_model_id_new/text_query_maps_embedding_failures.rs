use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::a::enqueue_error::EnqueueError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use crate::a::scoring::Scoring;
use crate::f::similarity_report::SimilarityReport;
use crate::a::stage_addons::StageAddons;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::query_error::query_error;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_queue::text_queue;
use std::option::Option::None;
use std::string::ToString;
use std::vec::Vec;
use tokio::runtime::Builder;
use tokio::test;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Num;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Vectors;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Cancel;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Done;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Fail;

#[tokio::test]
async fn text_query_maps_embedding_failures() {
    let q = MockQueue::new(|_, _| Cancel);
    assert_eq!(
        query_error(& q, None). await, AddonError::Cancelled { stage : StageAddons::Embedding }
    );
    let q = MockQueue::new(|_, _| Fail("bad"));
    assert_eq!(
        query_error(& q, None). await, AddonError::TaskFailed { stage : StageAddons::Embedding,
        message : format!("{:?}", "bad".to_string()), }
    );
    let q = MockQueue::new(|_, _| Done(Num(1)));
    assert_eq!(
        query_error(& q, None). await, AddonError::UnexpectedOutput { stage :
        StageAddons::Embedding }
    );
    let q = MockQueue::new(|_, _| Done(Vectors(Vec::new())));
    assert_eq!(query_error(& q, None). await, AddonError::NoQueryVectors);
    let q = text_queue().failing_at(0);
    assert_eq!(
        query_error(& q, None). await, AddonError::Enqueue(EnqueueError("full"
        .to_string()))
    );
}
