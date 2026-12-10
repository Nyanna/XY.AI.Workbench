use crate::b::candidate_similarity::CandidateSimilarity;
use crate::e::candidate_source::CandidateSource;
use crate::a::extensions::Extensions;
#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::fixed_similarity::FixedSimilarity;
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
