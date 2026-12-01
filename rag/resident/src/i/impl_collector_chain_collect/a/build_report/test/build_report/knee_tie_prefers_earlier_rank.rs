use crate::a::entry_id::EntryId;
use crate::b::knee::Knee;
use crate::c::metrics::Metrics;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

#[test]
fn knee_tie_prefers_earlier_rank() {
    let ids = [eidSimilarity(1), eidSimilarity(2), eidSimilarity(3), eidSimilarity(4)];
    let m = compute_metrics(&[1.0, 0.0, 0.0, 0.0], &ids, 1.0).unwrap();
    let k = m.knee.unwrap();
    assert_eq!(k.rank, 1);
}
