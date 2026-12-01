use crate::f::run_similarity::a::candidate_similarity::CandidateSimilarity;
use crate::f::run_similarity::b::candidate_source::CandidateSource;
use crate::a::extensions::Extensions;
#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::failing_similarity::FailingSimilarity;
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
