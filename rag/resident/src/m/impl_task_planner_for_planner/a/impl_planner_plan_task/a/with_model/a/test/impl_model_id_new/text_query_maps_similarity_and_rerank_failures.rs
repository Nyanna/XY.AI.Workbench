use crate::b::addon_error::AddonError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::reply::Reply;
use crate::i::text_query_fn::a::text_query::a::rerank_policy::RerankPolicy;
use crate::a::scoring::Scoring;
use crate::f::similarity_report::SimilarityReport;
use crate::a::stage_addons::StageAddons;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::query_error::query_error;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn text_query_maps_similarity_and_rerank_failures() {
    let q = MockQueue::new(|d, _| match d {
        Data::Embed(_) => Reply::Done(Out::Vectors(vec![vec![1.0]])),
        _ => Reply::Done(Out::Num(1)),
    });
    assert_eq!(
        query_error(& q, None). await, AddonError::UnexpectedOutput { stage :
        StageAddons::Similarity }
    );
    let q = MockQueue::new(|d, _| match d {
        Data::Embed(_) => Reply::Done(Out::Vectors(vec![vec![1.0]])),
        _ => Reply::Cancel,
    });
    assert_eq!(
        query_error(& q, None). await, AddonError::Cancelled { stage : StageAddons::Similarity
        }
    );
    let q = MockQueue::new(|d, n| match (d, n) {
        (Data::Embed(_), _) => Reply::Done(Out::Vectors(vec![vec![1.0]])),
        (_, 1) => Reply::Done(Out::Report(report_of(&[1]))),
        _ => Reply::Fail("rr"),
    });
    let policy: Arc<RerankPolicy> = Arc::new(|_: &SimilarityReport| Some(
        Scoring::Cosine,
    ));
    assert_eq!(
        query_error(& q, Some(policy)). await, AddonError::TaskFailed { stage :
        StageAddons::Rerank, message : format!("{:?}", "rr".to_string()), }
    );
}
