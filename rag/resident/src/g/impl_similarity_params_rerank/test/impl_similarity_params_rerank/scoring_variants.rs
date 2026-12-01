use crate::f::run_similarity::a::candidate_similarity::CandidateSimilarity;
#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::fixed_similarity::FixedSimilarity;
use crate::b::hit_result::HitResult;
use crate::a::scoring::Scoring;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::cand_similarity::candSimilarity;
#[cfg(test)]
use crate::g::impl_similarity_params_rerank::impl_similarity_params_rerank::tests::params_similarity::paramsSimilarity;
use crate::f::run_similarity::run_similarity::run_similarity;
use std::ops::Fn;
use std::ops::Index;

#[test]
fn scoring_variants() {
    let src = FixedSimilarity(vec![candSimilarity(1, & [3.0, 4.0], false)]);
    let q = vec![vec![0.0, 0.0]];
    let s = |sc| {
        run_similarity(&src, &q, &paramsSimilarity().with_scoring(sc))
            .unwrap()
            .per_query[0][0]
            .score
    };
    assert_eq!(s(Scoring::Cosine), 0.0);
    assert_eq!(s(Scoring::DotProduct), 0.0);
    assert_eq!(s(Scoring::NegEuclidean), - 5.0);
}
