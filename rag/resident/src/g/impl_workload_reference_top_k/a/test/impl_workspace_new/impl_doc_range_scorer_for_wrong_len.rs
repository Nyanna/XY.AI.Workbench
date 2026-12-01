use crate::f::compare_scorers::a::doc_range_scorer::DocRangeScorer;
use crate::b::doc_source::DocSource;
use crate::b::query_batch::QueryBatch;
use crate::a::scorer_error::ScorerError;
use crate::a::segment_id::SegmentId;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::wrong_len::WrongLen;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl DocRangeScorer for WrongLen {
    fn score_range(
        &self,
        _: &dyn DocSource,
        _: SegmentId,
        _: Workspace,
        _: &QueryBatch,
    ) -> Result<Vec<f32>, ScorerError> {
        Ok(vec![0.0])
    }
}
