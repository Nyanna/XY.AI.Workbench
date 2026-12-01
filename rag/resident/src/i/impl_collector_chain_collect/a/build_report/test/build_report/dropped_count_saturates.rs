use crate::b::hit_result::HitResult;
use crate::a::report_error::ReportError;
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
fn dropped_count_saturates() {
    let mut inp = input(vec![hitSimilarity(1, f32::NAN, false)]);
    inp.dropped_count = usize::MAX;
    let p = paramsSimilarityReport(5);
    let r = build_report(TaskId(1), Some(&p), &inp, opts(), &no_link).unwrap();
    assert_eq!(r.dropped_count, usize::MAX);
}
