#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::failing_similarity::FailingSimilarity;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::params_similarity::paramsSimilarity;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::run_similarity;

#[test]
fn empty_query_vector_errors_before_source() {
    let r = run_similarity(&FailingSimilarity, &[vec![1.0], vec![]], &paramsSimilarity());
    assert_eq!(r.unwrap_err(), SimilarityError::EmptyQueryVector { query : 1 });
}
