use crate::d::chunk_error::ChunkError;
use crate::f::score_range::b::chunk_outcome::ChunkOutcome;
use crate::a::chunk_sizer::ChunkSizer;
use crate::b::doc_source::DocSource;
use crate::a::preemption_gate::PreemptionGate;
use crate::b::query_batch::QueryBatch;
use crate::c::range_scorer::RangeScorer;
use crate::a::segment_id::SegmentId;
use crate::f::score_range::a::task_class::TaskClass;
use crate::f::score_range::a::tile_scorer::TileScorer;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
use crate::f::score_range::c::run_chunks::run_chunks::run_chunks;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Duration;
use crate::d::chunk_error::ChunkError::Score;

#[allow(clippy::too_many_arguments)]
pub(crate) fn score_range<S: TileScorer>(
    sizer: &mut ChunkSizer,
    scorer: &S,
    src: &dyn DocSource,
    batch: &QueryBatch,
    segment: SegmentId,
    range: Workspace,
    budget: Duration,
    class: TaskClass,
    gate: &PreemptionGate,
    rs: &mut RangeScorer,
) -> Result<ChunkOutcome, ChunkError<S::Error>> {
    run_chunks(sizer, range, budget, class, gate, |tile| {
        let scores = scorer
            .score_tile(batch, segment, tile)
            .map_err(Score)?;
        rs.add_range(src, segment, tile, &scores)?;
        Ok(())
    })
}
