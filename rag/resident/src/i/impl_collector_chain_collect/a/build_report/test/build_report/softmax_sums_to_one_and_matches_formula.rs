use crate::a::entry_id::EntryId;
use crate::c::metrics::Metrics;
use crate::a::softmax::Softmax;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::close_similarity::closeSimilarity;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;
use std::iter::Iterator;
use std::ops::Div;
use std::ops::Index;
use std::ops::Mul;

#[test]
fn softmax_sums_to_one_and_matches_formula() {
    let m = compute_metrics(&[1.0, 0.5, 0.0], &[eidSimilarity(1), eidSimilarity(2), eidSimilarity(3)], 0.5).unwrap();
    let sm = m.softmax.unwrap();
    assert_eq!(sm.temperature, 0.5);
    assert!(closeSimilarity(sm.probabilities.iter().sum::< f64 > (), 1.0));
    let w = [1.0f64, (-1.0f64).exp(), (-2.0f64).exp()];
    let total: f64 = w.iter().sum();
    for (p, w) in sm.probabilities.iter().zip(w.iter()) {
        assert!(closeSimilarity(* p, w / total));
    }
    assert!(closeSimilarity(sm.top_probability, sm.probabilities[0]));
    let h: f64 = -sm.probabilities.iter().map(|p| p * p.ln()).sum::<f64>();
    assert!(closeSimilarity(sm.entropy, h));
    assert!(sm.entropy >= 0.0);
}
