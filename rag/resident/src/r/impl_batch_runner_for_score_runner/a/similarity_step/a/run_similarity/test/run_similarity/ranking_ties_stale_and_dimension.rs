use crate::b::candidate_similarity::CandidateSimilarity;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::fixed_similarity::FixedSimilarity;
use crate::b::hit_result::HitResult;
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
fn ranking_ties_stale_and_dimension() {
    let src = FixedSimilarity(
        vec![
            candSimilarity(3, & [1.0, 0.0], false), candSimilarity(2, & [1.0, 0.0], true), candSimilarity(1, & [0.0,
            1.0], false), candSimilarity(9, & [1.0], false), candSimilarity(2, & [0.0, 1.0], false),
        ],
    );
    let out = run_similarity(&src, &[vec![1.0, 0.0]], &paramsSimilarity().with_top_k(2)).unwrap();
    let h = &out.per_query[0];
    assert_eq!(h.len(), 2);
    assert_eq!(h[0].id, EntryId(2));
    assert!(h[0].stale);
    assert_eq!(h[1].id, EntryId(3));
}
