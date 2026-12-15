use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::b::report_hit::ReportHit;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use std::clone::Clone;
use std::iter::Iterator;
use std::vec::Vec;
use crate::d::scope::Scope::Set;

/// Rerank job from a report: same queries, scope narrowed to the report's hit IDs, given scoring.
pub(crate) fn rerank_job(
    queries: Vec<Vec<f32>>,
    report: &SimilarityReport,
    scoring: Scoring,
) -> SimilarityJob {
    let mut params = report.params.clone();
    params.scope = Set(
        EntrySet::from_ids(report.hits.iter().map(|h| h.entry_id.0)),
    );
    params.scoring = scoring;
    SimilarityJob { queries, params }
}
