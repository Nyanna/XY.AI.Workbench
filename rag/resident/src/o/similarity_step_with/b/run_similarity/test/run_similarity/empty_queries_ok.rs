use crate::o::similarity_step_with::b::run_similarity::run_similarity::tests::failing_similarity::FailingSimilarity;
use crate::b::hit_result::HitResult;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::o::similarity_step_with::b::run_similarity::run_similarity::tests::params_similarity::paramsSimilarity;
use crate::o::similarity_step_with::b::run_similarity::run_similarity::run_similarity;

#[test]
fn empty_queries_ok() {
    let out = run_similarity(&FailingSimilarity, &[], &paramsSimilarity()).unwrap();
    assert!(out.per_query.is_empty());
}
