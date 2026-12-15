use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::c::entry_set::EntrySet;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::b::report_hit::ReportHit;
use crate::i::text_query_fn::a::text_query::a::rerank_policy::RerankPolicy;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::i::text_query_fn::a::text_query::text_query::TextQuery;
use crate::i::text_query_fn::a::text_query_outcome::TextQueryOutcome;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;
use crate::i::text_query_fn::text_query_fn::text_query;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_query_with::text_query_with;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_queue::text_queue;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use tokio::runtime::Builder;
use tokio::test;
use crate::a::scoring::Scoring::DotProduct;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Sim;

#[tokio::test]
async fn text_query_runs_rerank_when_policy_decides() {
    let q = text_queue();
    let policy: Arc<RerankPolicy> = Arc::new(|r: &SimilarityReport| {
        if r.hits.len() > 2 { Some(DotProduct) } else { None }
    });
    let outcome = text_query(&q, text_query_with(Some(policy))).await.unwrap();
    assert!(outcome.rerank.is_some());
    assert_eq!(outcome.report, report_of(& [1, 3]));
    let log = q.logged();
    assert_eq!(log.len(), 3);
    assert_eq!(log[2].1.priority, 3);
    match &log[2].0 {
        Sim(j) => {
            assert_eq!(j.queries, vec![vec![1.0, 0.0]]);
            assert_eq!(j.params.scoring, Scoring::DotProduct);
            assert_eq!(j.params.scope, Scope::Set(EntrySet::from_ids([1, 2, 3])));
        }
        _ => panic!("third task must be the rerank task"),
    }
}
