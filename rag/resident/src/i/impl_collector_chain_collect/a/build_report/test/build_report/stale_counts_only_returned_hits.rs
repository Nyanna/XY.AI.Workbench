use crate::b::hit_result::HitResult;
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
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn stale_counts_only_returned_hits() {
    let p = paramsSimilarityReport(2);
    let inp = input(
        vec![
            hitSimilarity(1, 0.9, true), hitSimilarity(2, 0.8, false), hitSimilarity(3, 0.7, true), hitSimilarity(4, f32::NAN,
                                                                                                                  true),
        ],
    );
    let r = build_report(TaskId(1), Some(&p), &inp, opts(), &no_link).unwrap();
    assert_eq!(r.stale_count, 1);
    assert!(r.hits[0].stale);
    assert!(! r.hits[1].stale);
}
