use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::b::ring_entry::RingEntry;
use crate::a::scoring::Scoring;
use crate::a::dot_cpu::dotCpu;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::a::score::tests::entry::entry;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::a::run_similarity::a::score::score;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scored_hits::scored_hits;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::DotProduct;
use crate::a::scoring::Scoring::NegEuclidean;

#[test]
fn scores_follow_the_cpu_reference_formulas() {
    let query = [0.3, -0.4, 0.5, 0.1];
    let documents = [[0.2, 0.1, -0.3, 0.9], [0.0, 0.0, 0.0, 0.0], [0.3, -0.4, 0.5, 0.1]];
    let ring: Vec<RingEntry> = (0..3).map(|i| entry(i, i == 1)).collect();
    let dots: Vec<f32> = documents.iter().map(|d| dotCpu(&query, d)).collect();
    let norms: Vec<f32> = documents.iter().map(|d| dotCpu(d, d)).collect();
    for scoring in [Cosine, DotProduct, NegEuclidean] {
        let hits = scored_hits(scoring, &query, &ring, &dots, &norms);
        for (hit, document) in hits.iter().zip(&documents) {
            let expected = score(scoring, &query, document);
            assert!((hit.score - expected).abs() < 1e-3, "{scoring:?}: {} vs {expected}", hit.score);
        }
        let flags: Vec<bool> = hits.iter().map(|hit| hit.stale).collect();
        assert_eq!(flags, vec![false, true, false]);
        let ids: Vec<EntryId> = hits.iter().map(|hit| hit.id).collect();
        assert_eq!(ids, vec![EntryId(0), EntryId(1), EntryId(2)]);
    }
}
