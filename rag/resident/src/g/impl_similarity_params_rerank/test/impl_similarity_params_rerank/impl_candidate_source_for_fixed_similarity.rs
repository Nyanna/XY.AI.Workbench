use crate::f::run_similarity::a::candidate_similarity::CandidateSimilarity;
use crate::f::run_similarity::b::candidate_source::CandidateSource;
use crate::a::extensions::Extensions;
#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::fixed_similarity::FixedSimilarity;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl CandidateSource for FixedSimilarity {
    fn candidates(
        &self,
        _: &IndexId,
        _: &Scope,
        _: Precision,
        _: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
        Ok(self.0.clone())
    }
}
