use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::d::embedding_task::EmbeddingTask;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use crate::i::text_query_fn::a::text_query::a::rerank_policy::RerankPolicy;
use crate::a::scoring::Scoring;
use crate::f::similarity_report::SimilarityReport;
use crate::a::stage_addons::StageAddons;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::query_error::query_error;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use tokio::runtime::Builder;
use tokio::test;
use crate::a::scoring::Scoring::Cosine;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Embed;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Num;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Report;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out::Vectors;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Cancel;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Done;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply::Fail;

#[tokio::test]
async fn text_query_maps_similarity_and_rerank_failures() {
    let q = MockQueue::new(|d, _| match d {
        Embed(_) => Done(Vectors(vec![vec![1.0]])),
        _ => Done(Num(1)),
    });
    assert_eq!(
        query_error(& q, None). await, AddonError::UnexpectedOutput { stage :
        StageAddons::Similarity }
    );
    let q = MockQueue::new(|d, _| match d {
        Embed(_) => Done(Vectors(vec![vec![1.0]])),
        _ => Cancel,
    });
    assert_eq!(
        query_error(& q, None). await, AddonError::Cancelled { stage : StageAddons::Similarity
        }
    );
    let q = MockQueue::new(|d, n| match (d, n) {
        (Embed(_), _) => Done(Vectors(vec![vec![1.0]])),
        (_, 1) => Done(Report(report_of(&[1]))),
        _ => Fail("rr"),
    });
    let policy: Arc<RerankPolicy> = Arc::new(|_: &SimilarityReport| Some(
        Cosine,
    ));
    assert_eq!(
        query_error(& q, Some(policy)). await, AddonError::TaskFailed { stage :
        StageAddons::Rerank, message : format!("{:?}", "rr".to_string()), }
    );
}
