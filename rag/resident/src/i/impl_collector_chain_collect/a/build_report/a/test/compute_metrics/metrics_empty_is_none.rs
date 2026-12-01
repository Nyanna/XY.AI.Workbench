use crate::a::entry_id::EntryId;
use crate::c::metrics::Metrics;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;

#[test]
fn metrics_empty_is_none() {
    assert!(compute_metrics(& [], & [], 1.0).is_none());
}
