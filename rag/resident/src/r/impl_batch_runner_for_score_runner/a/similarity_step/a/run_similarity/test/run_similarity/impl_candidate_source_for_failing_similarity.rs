use crate::b::candidate_similarity::CandidateSimilarity;
use crate::e::candidate_source::CandidateSource;
use crate::a::extensions::Extensions;
#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::failing_similarity::FailingSimilarity;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;

impl CandidateSource for FailingSimilarity {
    fn candidates(
        &self,
        _: &IndexId,
        _: &Scope,
        _: Precision,
        _: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
        Err(SourceErrorSimilarity("boom".into()))
    }
}
