use crate::a::entry_id::EntryId;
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
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::opts::opts;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::params_similarity_report::paramsSimilarityReport;
use std::cell::RefCell;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn lookup_called_once_per_returned_hit_in_rank_order() {
    let calls = RefCell::new(Vec::new());
    let lookup = |id: EntryId| {
        calls.borrow_mut().push(id.0);
        if id.0 == 2 { None } else { Some(format!("link-{}", id.0)) }
    };
    let p = paramsSimilarityReport(2);
    let inp = input(
        vec![
            hitSimilarity(1, 0.1, false), hitSimilarity(2, 0.9, false), hitSimilarity(3, 0.5, false), hitSimilarity(4, f32::NAN,
                                                                                                                    false)
        ],
    );
    let r = build_report(TaskId(1), Some(&p), &inp, opts(), &lookup).unwrap();
    assert_eq!(* calls.borrow(), vec![2, 3]);
    assert_eq!(r.hits[0].source_link, None);
    assert_eq!(r.hits[1].source_link.as_deref(), Some("link-3"));
}
