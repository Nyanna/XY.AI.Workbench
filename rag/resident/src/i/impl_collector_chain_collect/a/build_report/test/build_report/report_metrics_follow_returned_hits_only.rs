use crate::b::hit_result::HitResult;
use crate::c::metrics::Metrics;
use crate::a::report_error::ReportError;
use crate::a::report_options::ReportOptions;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::a::softmax::Softmax;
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
fn report_metrics_follow_returned_hits_only() {
    let p = paramsSimilarityReport(2);
    let inp = input(vec![hitSimilarity(1, 0.9, false), hitSimilarity(2, 0.7, false), hitSimilarity(3, 0.0, false)]);
    let r = build_report(TaskId(1), Some(&p), &inp, opts(), &no_link).unwrap();
    let m = r.metrics.unwrap();
    assert_eq!(m.count, 2);
    assert_eq!(m.worst, 0.7);
    assert_eq!(m.softmax.unwrap().probabilities.len(), 2);
}
