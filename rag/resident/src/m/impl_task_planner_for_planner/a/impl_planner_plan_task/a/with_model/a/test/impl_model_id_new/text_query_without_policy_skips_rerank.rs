use crate::b::addon_error::AddonError;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data;
use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_queue::MockQueue;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::out_enum::Out;
use crate::a::scoring::Scoring;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::f::similarity_report::SimilarityReport;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::i::text_query_fn::a::text_query::text_query::TextQuery;
use crate::i::text_query_fn::a::text_query_outcome::TextQueryOutcome;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::assert_send_addons::assert_sendAddons;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;
use crate::i::text_query_fn::text_query_fn::text_query;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_query_with::text_query_with;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_queue::text_queue;
use std::ops::Index;
use std::option::Option::None;
use std::string::ToString;
use tokio::runtime::Builder;
use tokio::test;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Embed;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::data::Data::Sim;

#[tokio::test]
async fn text_query_without_policy_skips_rerank() {
    let q = text_queue();
    let fut = text_query(&q, text_query_with(None));
    assert_sendAddons(&fut);
    let outcome = fut.await.unwrap();
    assert!(outcome.rerank.is_none());
    assert_eq!(outcome.report, report_of(& [3, 1, 2]));
    let log = q.logged();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].1.priority, 1);
    assert_eq!(log[1].1.priority, 2);
    match &log[0].0 {
        Embed(t) => {
            assert_eq!(t.mode, EmbeddingMode::Query);
            assert!(t.target.is_none());
            assert_eq!(t.input.texts(), & ["hello".to_string()]);
        }
        _ => panic!("first task must be the embedding task"),
    }
    match &log[1].0 {
        Sim(j) => assert_eq!(j.queries, vec![vec![1.0, 0.0]]),
        _ => panic!("second task must be the similarity task"),
    }
}
