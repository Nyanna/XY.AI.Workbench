use crate::a::entry_id::EntryId;
use crate::c::metrics::Metrics;
use crate::a::softmax::Softmax;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::close_similarity::closeSimilarity;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;
use std::iter::Iterator;

#[test]
fn softmax_is_stable_for_extreme_values() {
    let m = compute_metrics(&[1e30, -1e30], &[eidSimilarity(1), eidSimilarity(2)], 1e-6).unwrap();
    let sm = m.softmax.unwrap();
    assert!(sm.probabilities.iter().all(| p | p.is_finite()));
    assert!(closeSimilarity(sm.top_probability, 1.0));
    assert!(sm.entropy >= 0.0);
}
