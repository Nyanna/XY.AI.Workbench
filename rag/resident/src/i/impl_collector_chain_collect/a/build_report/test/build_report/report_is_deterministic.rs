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
fn report_is_deterministic() {
    let p = paramsSimilarityReport(3);
    let inp = input(
        vec![
            hitSimilarity(3, 0.3, false), hitSimilarity(1, 0.9, true), hitSimilarity(2, 0.3, false), hitSimilarity(4, 0.1, false)
        ],
    );
    let a = build_report(TaskId(1), Some(&p), &inp, opts(), &no_link).unwrap();
    let b = build_report(TaskId(1), Some(&p), &inp, opts(), &no_link).unwrap();
    assert_eq!(a.hits, b.hits);
    assert_eq!(a.metrics, b.metrics);
}
