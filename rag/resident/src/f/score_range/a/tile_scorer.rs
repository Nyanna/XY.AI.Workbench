use std::error::Error as errorError;
use crate::b::query_batch::QueryBatch;
use crate::a::segment_id::SegmentId;
use crate::a::workspace::Workspace;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::vec::Vec;

/// Scores one tile against all queries of the batch.
pub(crate) trait TileScorer: Send + Sync {
    type Error: errorError + Send + Sync + 'static;

    /// Query-major scores: `scores[q * tile.len() + i]` for slot `tile.start() + i`.
    fn score_tile(
        &self,
        batch: &QueryBatch,
        segment: SegmentId,
        tile: Workspace,
    ) -> Result<Vec<f32>, Self::Error>;
}
