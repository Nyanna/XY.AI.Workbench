use crate::a::dot_cpu::dotCpu;
use crate::a::entry_id::EntryId;
use crate::a::scoring::Scoring;
use crate::a::stamp::Stamp;
use crate::f::run_similarity::run_similarity::score;
use crate::t::resident_ring::RingEntry;
use crate::t::scored_hits::scored_hits;

fn entry(id: u64, stale: bool) -> RingEntry {
    RingEntry { entry: EntryId(id), slot: id as u32, resident: Stamp(1), stale }
}

#[test]
fn scores_follow_the_cpu_reference_formulas() {
    let query = [0.3, -0.4, 0.5, 0.1];
    let documents = [[0.2, 0.1, -0.3, 0.9], [0.0, 0.0, 0.0, 0.0], [0.3, -0.4, 0.5, 0.1]];
    let ring: Vec<RingEntry> = (0..3).map(|i| entry(i, i == 1)).collect();
    let dots: Vec<f32> = documents.iter().map(|d| dotCpu(&query, d)).collect();
    let norms: Vec<f32> = documents.iter().map(|d| dotCpu(d, d)).collect();
    for scoring in [Scoring::Cosine, Scoring::DotProduct, Scoring::NegEuclidean] {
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

#[test]
fn a_zero_vector_scores_zero_under_cosine() {
    let hits = scored_hits(Scoring::Cosine, &[1.0, 0.0], &[entry(1, false)], &[0.0], &[0.0]);
    assert_eq!(hits[0].score, 0.0);
}

#[test]
fn dot_products_need_no_norms() {
    let hits = scored_hits(Scoring::DotProduct, &[1.0, 0.0], &[entry(1, false)], &[0.75], &[]);
    assert_eq!(hits[0].score, 0.75);
}
