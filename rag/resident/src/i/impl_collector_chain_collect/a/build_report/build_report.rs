use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::c::metrics::Metrics;
use crate::a::report_error::ReportError;
use crate::b::report_hit::ReportHit;
use crate::a::report_options::ReportOptions;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::e::similarity_params::SimilarityParams;
use crate::f::similarity_report::SimilarityReport;
use crate::a::task_id::TaskId;
use crate::i::impl_collector_chain_collect::a::build_report::a::compute_metrics::compute_metrics;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::Ordering;
use std::cmp::PartialOrd;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;
use crate::a::report_error::ReportError::MissingSearchParams;
use std::cmp::Ordering::Equal;

pub(crate) fn build_report(
    task_id: TaskId,
    params: Option<&SimilarityParams>,
    input: &ScoredHitResult,
    options: ReportOptions,
    source_link: &dyn Fn(EntryId) -> Option<String>,
) -> Result<SimilarityReport, ReportError> {
    let params = params.ok_or(MissingSearchParams)?;
    let mut valid: Vec<&HitResult> = input
        .hits
        .iter()
        .filter(|h| h.score.is_finite())
        .collect();
    let local_dropped = input.hits.len() - valid.len();
    valid.sort_by(|a, b| rank_orderSimilarityReport(a, b));
    valid.truncate(params.top_k);
    let hits: Vec<ReportHit> = valid
        .iter()
        .map(|h| ReportHit {
            entry_id: h.id,
            score: h.score,
            stale: h.stale,
            source_link: source_link(h.id),
        })
        .collect();
    let stale_count = hits.iter().filter(|h| h.stale).count();
    let scores: Vec<f32> = hits.iter().map(|h| h.score).collect();
    let ids: Vec<EntryId> = hits.iter().map(|h| h.entry_id).collect();
    let metrics = compute_metrics(&scores, &ids, options.temperature);
    Ok(SimilarityReport {
        task_id,
        params: params.clone(),
        candidate_count: input.scored_count,
        dropped_count: input.dropped_count.saturating_add(local_dropped),
        stale_count,
        hits,
        metrics,
    })
}

pub(crate) fn rank_orderSimilarityReport(a: &HitResult, b: &HitResult) -> Ordering {
    b.score
        .partial_cmp(&a.score)
        .unwrap_or(Equal)
        .then_with(|| a.id.cmp(&b.id))
}

#[cfg(test)]
#[path = "test/build_report.rs"]
mod tests;
