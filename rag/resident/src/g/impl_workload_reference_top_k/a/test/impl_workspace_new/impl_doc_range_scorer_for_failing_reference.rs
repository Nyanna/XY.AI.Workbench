use crate::f::compare_scorers::a::doc_range_scorer::DocRangeScorer;
use crate::b::doc_source::DocSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::failing_reference::FailingReference;
use crate::b::query_batch::QueryBatch;
use crate::a::scorer_error::ScorerError;
use crate::a::segment_id::SegmentId;
use crate::a::workspace::Workspace;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;

impl DocRangeScorer for FailingReference {
    fn score_range(
        &self,
        _: &dyn DocSource,
        _: SegmentId,
        _: Workspace,
        _: &QueryBatch,
    ) -> Result<Vec<f32>, ScorerError> {
        Err("boom".into())
    }
}
