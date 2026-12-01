use crate::f::run_similarity::a::candidate_similarity::CandidateSimilarity;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::a::scoring::Scoring;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncSimilarity() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<IndexId>();
    assert_send_sync::<Scoring>();
    assert_send_sync::<Precision>();
    assert_send_sync::<SimilarityParams>();
    assert_send_sync::<CandidateSimilarity>();
    assert_send_sync::<SourceErrorSimilarity>();
    assert_send_sync::<SimilarityOutput>();
    assert_send_sync::<SimilarityError>();
}
