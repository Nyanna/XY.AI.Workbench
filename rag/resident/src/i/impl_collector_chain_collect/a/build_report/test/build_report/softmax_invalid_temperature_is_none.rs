use crate::a::entry_id::EntryId;
use crate::c::metrics::Metrics;
use crate::a::softmax::Softmax;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

#[test]
fn softmax_invalid_temperature_is_none() {
    for t in [0.0f32, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let m = compute_metrics(&[0.9, 0.5], &[eidSimilarity(1), eidSimilarity(2)], t).unwrap();
        assert!(m.softmax.is_none(), "temperature {t}");
        assert!(m.gap.is_some());
    }
}
