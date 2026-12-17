use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::e::similarity_params::SimilarityParams;
use crate::d::scope::Scope::All;
use crate::a::scoring::Scoring::Cosine;
use std::default::Default;
use crate::a::task_options::TaskOptions;
impl SimilarityParams {
    pub(crate) fn new(index: IndexId) -> Self {
        Self {
            index,
            top_k: 10,
            scope: All,
            scoring: Cosine,
            precision: TaskOptions::default().precision,
            extensions: Extensions::default(),
        }
    }
}
