use crate::b::doc_source::DocSource;
use crate::b::query_batch::QueryBatch;
use crate::a::scorer_error::ScorerError;
use crate::a::segment_id::SegmentId;
use crate::a::workspace::Workspace;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::vec::Vec;

pub(crate) trait DocRangeScorer: Send + Sync {
    /// Raw scores, query-major: `out[q * ws.len() + i]` is the score of query `q`
    /// for slot `ws.start() + i`.
    fn score_range(
        &self,
        src: &dyn DocSource,
        segment: SegmentId,
        ws: Workspace,
        batch: &QueryBatch,
    ) -> Result<Vec<f32>, ScorerError>;
}
