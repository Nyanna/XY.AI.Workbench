use crate::b::candidate_similarity::CandidateSimilarity;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::fixed_similarity::FixedSimilarity;
use crate::b::hit_result::HitResult;
use crate::a::scoring::Scoring;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::cand_similarity::candSimilarity;
#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::params_similarity::paramsSimilarity;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::run_similarity;
use std::ops::Index;

#[test]
fn nan_last_and_top_k_zero() {
    let src = FixedSimilarity(vec![candSimilarity(1, & [f32::NAN], false), candSimilarity(2, & [1.0], false)]);
    let out = run_similarity(
        &src,
        &[vec![1.0]],
        &paramsSimilarity().with_scoring(Scoring::DotProduct),
        )
        .unwrap();
    assert_eq!(out.per_query[0] [0].id, EntryId(2));
    assert_eq!(out.per_query[0] [1].id, EntryId(1));
    let out = run_similarity(&src, &[vec![1.0]], &paramsSimilarity().with_top_k(0)).unwrap();
    assert!(out.per_query[0].is_empty());
}
