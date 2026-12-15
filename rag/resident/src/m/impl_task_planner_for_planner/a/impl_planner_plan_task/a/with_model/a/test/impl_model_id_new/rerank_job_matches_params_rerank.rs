use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::b::report_hit::ReportHit;
use crate::a::scoring::Scoring;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::c::similarity_output::SimilarityOutput;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::report_of::report_of;
use crate::i::text_query_fn::b::rerank_job::rerank_job;
use std::clone::Clone;
use std::iter::Iterator;
use crate::a::scoring::Scoring::NegEuclidean;

#[test]
fn rerank_job_matches_params_rerank() {
    let report = report_of(&[5, 2, 9, 2]);
    let before = report.clone();
    let job = rerank_job(vec![vec![0.5, 0.5]], &report, NegEuclidean);
    assert_eq!(report, before);
    assert_eq!(job.queries, vec![vec![0.5, 0.5]]);
    let output = SimilarityOutput {
        per_query: vec![
            report.hits.iter().map(| h | HitResult { id : h.entry_id, score : h.score, stale :
            h.stale }).collect()
        ],
    };
    assert_eq!(job.params, report.params.rerank(& output, Scoring::NegEuclidean));
}
