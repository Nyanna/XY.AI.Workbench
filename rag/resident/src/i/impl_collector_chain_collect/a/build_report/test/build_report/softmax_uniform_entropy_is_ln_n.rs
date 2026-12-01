use crate::a::entry_id::EntryId;
use crate::c::metrics::Metrics;
use crate::a::softmax::Softmax;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::close_similarity::closeSimilarity;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

#[test]
fn softmax_uniform_entropy_is_ln_n() {
    let m = compute_metrics(&[0.5; 4], &[eidSimilarity(1), eidSimilarity(2), eidSimilarity(3), eidSimilarity(4)], 1.0).unwrap();
    let sm = m.softmax.unwrap();
    assert!(closeSimilarity(sm.entropy, 4f64.ln()));
}
