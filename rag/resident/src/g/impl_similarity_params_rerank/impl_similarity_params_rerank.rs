use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use std::clone::Clone;

impl SimilarityParams {
    pub(crate) fn rerank(&self, prev: &SimilarityOutput, scoring: Scoring) -> SimilarityParams {
        SimilarityParams {
            index: self.index.clone(),
            top_k: self.top_k,
            scope: prev.narrowed_scope(),
            scoring,
            precision: self.precision,
            extensions: self.extensions.clone(),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_similarity_params_rerank.rs"]
mod tests;
