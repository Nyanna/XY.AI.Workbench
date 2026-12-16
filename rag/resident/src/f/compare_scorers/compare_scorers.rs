use crate::d::compare_error::CompareError::Candidate;
use crate::d::compare_error::CompareError::Reference;
use crate::d::compare_error::CompareError::UnsupportedDType;
use crate::d::compare_error::CompareError;
use crate::d::compare_report::CompareReport;
use crate::a::d_type_d::DTypeD;
use crate::c::deviation::Deviation;
use crate::f::compare_scorers::a::doc_range_scorer::DocRangeScorer;
use crate::b::doc_source::DocSource;
use crate::a::hit_topk::HitTopk;
use crate::b::query_batch::QueryBatch;
use crate::c::range_scorer::RangeScorer;
use crate::a::segment_id::SegmentId;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
use crate::f::compare_scorers::a::compare_hits::compare_hits;
use crate::f::compare_scorers::a::tolerance::tolerance;
use log::warn;
use std::iter::Extend;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

#[allow(clippy::too_many_arguments)]
pub(crate) fn compare_scorers(
    candidate: &dyn DocRangeScorer,
    reference: &dyn DocRangeScorer,
    src: &dyn DocSource,
    segment: SegmentId,
    workspaces: &[Workspace],
    batch: &QueryBatch,
    k: usize,
    dtype: DTypeD,
) -> Result<CompareReport, CompareError> {
    let tol = tolerance(dtype).ok_or(UnsupportedDType(dtype))?;
    let mut cand_top = RangeScorer::new(batch.len(), k);
    let mut ref_top = RangeScorer::new(batch.len(), k);
    for &ws in workspaces {
        if ws.is_empty() {
            continue;
        }
        let scores = candidate
            .score_range(src, segment, ws, batch)
            .map_err(Candidate)?;
        cand_top.add_range(src, segment, ws, &scores)?;
        let scores = reference
            .score_range(src, segment, ws, batch)
            .map_err(Reference)?;
        ref_top.add_range(src, segment, ws, &scores)?;
    }
    let candidate_hits = cand_top.into_results();
    let reference_hits = ref_top.into_results();
    let mut deviations = Vec::new();
    for (query, (c, r)) in candidate_hits.iter().zip(&reference_hits).enumerate() {
        deviations.extend(compare_hits(segment, query, c, r, tol));
    }
    for d in &deviations {
        warn!("{d}");
    }
    Ok(CompareReport {
        candidate: candidate_hits,
        reference: reference_hits,
        deviations,
    })
}
