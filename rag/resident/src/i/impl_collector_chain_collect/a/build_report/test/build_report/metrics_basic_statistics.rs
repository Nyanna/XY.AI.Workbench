use crate::a::entry_id::EntryId;
use crate::c::metrics::Metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::close_similarity::closeSimilarity;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;
use std::convert::From;
use std::iter::Iterator;
use std::ops::Sub;

#[test]
fn metrics_basic_statistics() {
    let m = compute_metrics(
        &[0.9, 0.7, 0.5, 0.1],
        &[eidSimilarity(1), eidSimilarity(2), eidSimilarity(3), eidSimilarity(4)],
        1.0,
        )
        .unwrap();
    assert_eq!(m.count, 4);
    assert_eq!(m.best, 0.9);
    assert_eq!(m.worst, 0.1);
    let s = [0.9f32, 0.7, 0.5, 0.1].map(f64::from);
    let mean = s.iter().sum::<f64>() / 4.0;
    assert!(closeSimilarity(m.mean, mean));
    let sd = (s.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / 4.0).sqrt();
    assert!(closeSimilarity(m.std_dev, sd));
    assert!(closeSimilarity(m.gap.unwrap(), s[0] - s[1]));
    assert!(closeSimilarity(m.spread.unwrap(), s[0] - s[3]));
    assert!(closeSimilarity(m.z_score.unwrap(), (s[0] - mean) / sd));
}
