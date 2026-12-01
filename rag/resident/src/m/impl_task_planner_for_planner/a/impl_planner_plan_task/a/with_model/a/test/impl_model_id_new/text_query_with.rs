use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::i::text_query_fn::a::text_query::a::rerank_policy::RerankPolicy;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::a::task_params::TaskParams;
use crate::i::text_query_fn::a::text_query::text_query::TextQuery;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::params_with_priority::params_with_priority;
use crate::a::precision::Precision as EmbPrecision;
use std::option::Option;
use std::string::ToString;
use std::sync::Arc;

pub(crate) fn text_query_with(rerank: Option<Arc<RerankPolicy>>) -> TextQuery {
    TextQuery {
        text: "hello".to_string(),
        model: ModelId::new("m"),
        precision: EmbPrecision::F32,
        embed_extensions: Extensions::new(),
        search: SimilarityParams::new(IndexId::new("7")).with_top_k(3),
        embed_task_params: params_with_priority(1),
        search_task_params: params_with_priority(2),
        rerank_task_params: params_with_priority(3),
        rerank,
    }
}
