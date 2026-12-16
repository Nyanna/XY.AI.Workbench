use crate::b::hit_result::HitResult;
use crate::b::ring_entry::RingEntry;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::settle_score::a::scored_hits::tests::entry::entry;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::settle_score::a::scored_hits::scored_hits;
use crate::a::scoring::Scoring::DotProduct;
use std::ops::Index;

#[test]
fn dot_products_need_no_norms() {
    let hits = scored_hits(DotProduct, &[1.0, 0.0], &[entry(1, false)], &[0.75], &[]);
    assert_eq!(hits[0].score, 0.75);
}
