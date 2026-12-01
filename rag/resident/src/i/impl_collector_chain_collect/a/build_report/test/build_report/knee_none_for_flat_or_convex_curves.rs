use crate::a::entry_id::EntryId;
use crate::b::knee::Knee;
use crate::c::metrics::Metrics;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

#[test]
fn knee_none_for_flat_or_convex_curves() {
    let ids = [eidSimilarity(1), eidSimilarity(2), eidSimilarity(3)];
    assert!(compute_metrics(& [0.5, 0.5, 0.5], & ids, 1.0).unwrap().knee.is_none());
    assert!(compute_metrics(& [1.0, 0.2, 0.0], & ids, 1.0).unwrap().knee.is_some());
    assert!(compute_metrics(& [1.0, 0.6, 0.0], & ids, 1.0).unwrap().knee.is_none());
}
