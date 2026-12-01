use crate::b::addon_error::AddonError;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::i::text_query_fn::a::text_query::a::rerank_policy::RerankPolicy;
use crate::a::scoring::Scoring;
use crate::f::similarity_report::SimilarityReport;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::i::text_query_fn::a::text_query::text_query::TextQuery;
use crate::i::text_query_fn::a::text_query_outcome::TextQueryOutcome;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;
use crate::i::text_query_fn::text_query_fn::text_query;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_query_with::text_query_with;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_queue::text_queue;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn text_query_policy_declining_yields_first_report() {
    let q = text_queue();
    let policy: Arc<RerankPolicy> = Arc::new(|_: &SimilarityReport| None);
    let outcome = text_query(&q, text_query_with(Some(policy))).await.unwrap();
    assert!(outcome.rerank.is_none());
    assert_eq!(outcome.report, report_of(& [3, 1, 2]));
    assert_eq!(q.logged().len(), 2);
}
