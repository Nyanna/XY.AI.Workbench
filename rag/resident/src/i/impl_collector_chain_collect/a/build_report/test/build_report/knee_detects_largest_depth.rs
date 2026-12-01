use crate::a::entry_id::EntryId;
use crate::b::knee::Knee;
use crate::c::metrics::Metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::close_similarity::closeSimilarity;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;
use std::convert::From;

#[test]
fn knee_detects_largest_depth() {
    let ids = [eidSimilarity(10), eidSimilarity(11), eidSimilarity(12), eidSimilarity(13), eidSimilarity(14)];
    let m = compute_metrics(&[1.0, 0.9, 0.2, 0.15, 0.1], &ids, 1.0).unwrap();
    let k = m.knee.unwrap();
    assert_eq!(k.rank, 2);
    assert_eq!(k.entry_id, eidSimilarity(12));
    let line = 1.0 + (0.1f32 as f64 - 1.0) * 2.0 / 4.0;
    assert!(closeSimilarity(k.depth, line - f64::from(0.2f32)));
    assert!(k.depth > 0.0);
}
