use crate::b::hit_result::HitResult;
use crate::b::ring_entry::RingEntry;
use crate::a::scoring::Scoring;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::a::score::tests::entry::entry;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scored_hits::scored_hits;
use std::ops::Index;
use crate::a::scoring::Scoring::DotProduct;

#[test]
fn dot_products_need_no_norms() {
    let hits = scored_hits(DotProduct, &[1.0, 0.0], &[entry(1, false)], &[0.75], &[]);
    assert_eq!(hits[0].score, 0.75);
}
