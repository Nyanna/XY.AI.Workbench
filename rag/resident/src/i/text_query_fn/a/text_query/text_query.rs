use crate::a::extensions::Extensions;
use crate::a::model_id::ModelId;
use crate::i::text_query_fn::a::text_query::a::rerank_policy::RerankPolicy;
use crate::e::similarity_params::SimilarityParams;
use crate::a::task_params::TaskParams;
use crate::a::precision::Precision as EmbPrecision;
use std::option::Option;
use std::string::String;
use std::sync::Arc;

pub(crate) struct TextQuery {
    pub(crate) text: String,
    pub(crate) model: ModelId,
    pub(crate) precision: EmbPrecision,
    pub(crate) embed_extensions: Extensions,
    pub(crate) search: SimilarityParams,
    pub(crate) embed_task_params: TaskParams,
    pub(crate) search_task_params: TaskParams,
    pub(crate) rerank_task_params: TaskParams,
    pub(crate) rerank: Option<Arc<RerankPolicy>>,
}

#[cfg(test)]
#[path = "test/text_query.rs"]
mod tests;
