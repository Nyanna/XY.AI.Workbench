use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use std::default::Default;

impl SimilarityParams {
    pub(crate) fn new(index: IndexId) -> Self {
        Self {
            index,
            top_k: 10,
            scope: Scope::All,
            scoring: Scoring::Cosine,
            precision: Precision::default(),
            extensions: Extensions::default(),
        }
    }
}
