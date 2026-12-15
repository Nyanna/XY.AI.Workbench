use crate::b::candidate_similarity::CandidateSimilarity;
use crate::c::entry_set::EntrySet;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::fixed_similarity::FixedSimilarity;
use crate::b::hit_result::HitResult;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::b::similarity_error::SimilarityError;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::c::task_result::TaskResult;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::cand_similarity::candSimilarity;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::tests::params_similarity::paramsSimilarity;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::run_similarity::run_similarity;
use crate::a::scoring::Scoring::DotProduct;
use crate::c::task_result::TaskResult::Hits;

#[test]
fn rerank_and_task_result() {
    let src = FixedSimilarity(vec![candSimilarity(1, & [1.0], false), candSimilarity(2, & [2.0], true)]);
    let p = paramsSimilarity();
    let out = run_similarity(&src, &[vec![1.0], vec![1.0]], &p).unwrap();
    let r = p.rerank(&out, DotProduct);
    assert_eq!(r.scoring, Scoring::DotProduct);
    assert_eq!(p.scoring, Scoring::Cosine);
    assert!(matches!(r.scope, Scope::Set(_)));
    match out.into_task_result() {
        Hits(h) => assert_eq!(h.len(), 4),
        _ => panic!("expected hits"),
    }
}
