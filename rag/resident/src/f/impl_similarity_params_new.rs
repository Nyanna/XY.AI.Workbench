use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::e::similarity_params::SimilarityParams;
use std::default::Default;
use crate::a::scoring::Scoring::Cosine;
use crate::d::scope::Scope::All;

impl SimilarityParams {
    pub(crate) fn new(index: IndexId) -> Self {
        Self {
            index,
            top_k: 10,
            scope: All,
            scoring: Cosine,
            precision: Precision::default(),
            extensions: Extensions::default(),
        }
    }
}
