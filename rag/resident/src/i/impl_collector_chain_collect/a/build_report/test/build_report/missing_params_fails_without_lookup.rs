use crate::a::entry_id::EntryId;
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
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::opts::opts;
use std::cell::RefCell;
use std::ops::Deref;
use std::ops::DerefMut;
use std::option::Option::None;

#[test]
fn missing_params_fails_without_lookup() {
    let calls = RefCell::new(0usize);
    let lookup = |_: EntryId| {
        *calls.borrow_mut() += 1;
        None
    };
    let r = build_report(
        TaskId(1),
        None,
        &input(vec![hitSimilarity(1, 0.5, false)]),
        opts(),
        &lookup,
    );
    assert_eq!(r.unwrap_err(), ReportError::MissingSearchParams);
    assert_eq!(* calls.borrow(), 0);
}
