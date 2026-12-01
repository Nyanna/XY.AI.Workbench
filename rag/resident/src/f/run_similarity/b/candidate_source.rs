use crate::f::run_similarity::a::candidate_similarity::CandidateSimilarity;
use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::vec::Vec;

pub(crate) trait CandidateSource: Send + Sync {
    fn candidates(
        &self,
        index: &IndexId,
        scope: &Scope,
        precision: Precision,
        extensions: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity>;
}
