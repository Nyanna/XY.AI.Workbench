use crate::a::entry_id::EntryId;
use crate::b::knee::Knee;
use crate::c::metrics::Metrics;
use crate::a::softmax::Softmax;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

#[test]
fn metrics_single_hit() {
    let m = compute_metrics(&[0.5], &[eidSimilarity(1)], 1.0).unwrap();
    assert_eq!(m.count, 1);
    assert!(m.gap.is_none());
    assert!(m.spread.is_none());
    assert!(m.z_score.is_none());
    assert!(m.knee.is_none());
    let sm = m.softmax.unwrap();
    assert_eq!(sm.probabilities, vec![1.0]);
    assert_eq!(sm.top_probability, 1.0);
    assert_eq!(sm.entropy, 0.0);
    assert!(sm.entropy.is_sign_positive());
}
