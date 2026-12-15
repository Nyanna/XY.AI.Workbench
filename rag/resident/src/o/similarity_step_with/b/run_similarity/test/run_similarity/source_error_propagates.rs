use crate::o::similarity_step_with::b::run_similarity::run_similarity::tests::failing_similarity::FailingSimilarity;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::o::similarity_step_with::b::run_similarity::run_similarity::tests::params_similarity::paramsSimilarity;
use crate::o::similarity_step_with::b::run_similarity::run_similarity::run_similarity;
use std::convert::Into;

#[test]
fn source_error_propagates() {
    let r = run_similarity(&FailingSimilarity, &[vec![1.0]], &paramsSimilarity());
    assert_eq!(r.unwrap_err(), SimilarityError::Source(SourceErrorSimilarity("boom".into())));
}
