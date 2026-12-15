use crate::c::entry_set::EntrySet;
use crate::b::report_hit::ReportHit;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;
use crate::i::text_query_fn::b::rerank_job::rerank_job;
use std::ops::IndexMut;
use std::vec::Vec;
use crate::a::scoring::Scoring::Cosine;

#[test]
fn rerank_job_keeps_stale_hits_and_handles_empty_report() {
    let mut report = report_of(&[1, 2]);
    report.hits[0].stale = true;
    let job = rerank_job(Vec::new(), &report, Cosine);
    assert_eq!(job.params.scope, Scope::Set(EntrySet::from_ids([1, 2])));
    let empty = report_of(&[]);
    let job = rerank_job(Vec::new(), &empty, Cosine);
    assert_eq!(job.params.scope, Scope::Set(EntrySet::empty()));
    assert_eq!(job.params.top_k, empty.params.top_k);
}
