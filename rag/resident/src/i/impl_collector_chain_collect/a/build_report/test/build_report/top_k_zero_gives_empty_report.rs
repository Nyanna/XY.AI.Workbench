use crate::b::hit_result::HitResult;
use crate::c::metrics::Metrics;
use crate::a::report_error::ReportError;
use crate::b::report_hit::ReportHit;
use crate::a::report_options::ReportOptions;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::a::task_id::TaskId;
use crate::i::impl_collector_chain_collect::a::build_report::build_report::build_report;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::hit_similarity::hitSimilarity;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::input::input;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::no_link::no_link;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::opts::opts;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::params_similarity_report::paramsSimilarityReport;
use std::option::Option::Some;

#[test]
fn top_k_zero_gives_empty_report() {
    let p = paramsSimilarityReport(0);
    let r = build_report(
        TaskId(1),
        Some(&p),
        &input(vec![hitSimilarity(1, 0.5, true)]),
        opts(),
        &no_link,
        )
        .unwrap();
    assert!(r.hits.is_empty());
    assert!(r.metrics.is_none());
    assert_eq!(r.stale_count, 0);
}
