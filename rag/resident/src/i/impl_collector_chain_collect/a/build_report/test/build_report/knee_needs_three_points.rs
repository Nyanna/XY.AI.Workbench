use crate::a::entry_id::EntryId;
use crate::b::knee::Knee;
use crate::c::metrics::Metrics;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

#[test]
fn knee_needs_three_points() {
    let m = compute_metrics(&[0.9, 0.1], &[eidSimilarity(1), eidSimilarity(2)], 1.0).unwrap();
    assert!(m.knee.is_none());
}
