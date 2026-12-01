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
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;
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
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn sorts_descending_with_id_tiebreak_and_truncates() {
    let inp = input(
        vec![
            hitSimilarity(5, 0.5, false), hitSimilarity(9, 0.9, false), hitSimilarity(2, 0.5, false), hitSimilarity(1, 0.1,
                                                                                                                    false),
        ],
    );
    let p = paramsSimilarityReport(3);
    let r = build_report(TaskId(3), Some(&p), &inp, opts(), &no_link).unwrap();
    let ids: Vec<u64> = r.hits.iter().map(|h| h.entry_id.0).collect();
    assert_eq!(ids, vec![9, 2, 5]);
    assert_eq!(r.task_id, TaskId(3));
    assert_eq!(r.candidate_count, 4);
    assert_eq!(r.params.top_k, 3);
    assert_eq!(inp.hits.len(), 4);
    assert_eq!(inp.hits[0].id, eidSimilarity(5));
}
