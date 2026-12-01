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
use crate::i::text_query_fn::a::text_query::text_query::TextQuery;
use crate::i::text_query_fn::a::text_query_outcome::TextQueryOutcome;
use crate::i::text_query_fn::text_query_fn::text_query;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::text_query_with::text_query_with;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;

pub(crate) async fn query_error(q: &MockQueue, rerank: Option<Arc<RerankPolicy>>) -> AddonError {
    match text_query(q, text_query_with(rerank)).await {
        Ok(_) => panic!("expected error"),
        Err(e) => e,
    }
}
