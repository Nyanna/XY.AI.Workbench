#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::failing_similarity::FailingSimilarity;
use crate::b::hit_result::HitResult;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::params_similarity::paramsSimilarity;
use crate::f::run_similarity::run_similarity::run_similarity;

#[test]
fn empty_queries_ok() {
    let out = run_similarity(&FailingSimilarity, &[], &paramsSimilarity()).unwrap();
    assert!(out.per_query.is_empty());
}
