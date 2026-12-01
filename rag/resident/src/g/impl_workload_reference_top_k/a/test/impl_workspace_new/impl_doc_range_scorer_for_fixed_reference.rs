use crate::f::compare_scorers::a::doc_range_scorer::DocRangeScorer;
use crate::b::doc_source::DocSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::fixed_reference::FixedReference;
use crate::b::query_batch::QueryBatch;
use crate::a::scorer_error::ScorerError;
use crate::a::segment_id::SegmentId;
use crate::a::workspace::Workspace;
use std::ops::Index;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl DocRangeScorer for FixedReference {
    fn score_range(
        &self,
        _src: &dyn DocSource,
        _segment: SegmentId,
        ws: Workspace,
        batch: &QueryBatch,
    ) -> Result<Vec<f32>, ScorerError> {
        let w = ws.len() as usize;
        let mut out = Vec::new();
        for _ in 0..batch.len() {
            out.extend_from_slice(&self.0[ws.start() as usize..ws.start() as usize + w]);
        }
        Ok(out)
    }
}
