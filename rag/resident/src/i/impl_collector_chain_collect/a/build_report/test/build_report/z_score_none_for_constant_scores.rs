use crate::a::entry_id::EntryId;
use crate::c::metrics::Metrics;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

#[test]
fn z_score_none_for_constant_scores() {
    let m = compute_metrics(&[0.5, 0.5, 0.5], &[eidSimilarity(1), eidSimilarity(2), eidSimilarity(3)], 1.0).unwrap();
    assert!(m.z_score.is_none());
    assert!(m.std_dev < 1e-9);
}
