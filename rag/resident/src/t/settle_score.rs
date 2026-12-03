use crate::a::operation_kind::OperationKind;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::f::run_similarity::run_similarity::rank_orderSimilarity;
use crate::t::gpu_score_runner::GpuScoreRunner;
use crate::t::op_error::op_error;
use crate::t::pending_score::PendingScore;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::scored_hits::scored_hits;
/// Reads the scores of a completed launch, assigns the slots to their entries and ranks the hits.
/// A slot that no longer holds the entry it was launched for has been reused in the meantime;
/// its hit is dropped. The workspace region stays with the caller.
pub(crate) fn settle_score(
    runner: &GpuScoreRunner,
    pending: &PendingScore,
) -> Result<ScoredHitResult, ResidentTaskError> {
    let fail = |reason: String| {
        op_error(runner.closer.device, OperationKind::Similarity, reason)
    };
    let mut bytes = vec![0u8; pending.ring.len() * 4];
    runner
        .workspace
        .region
        .read(pending.scores_at, &mut bytes)
        .map_err(|e| fail(format!("scores: {e}")))?;
    let dots: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    let scored = scored_hits(
        pending.scoring,
        &pending.query,
        &pending.ring,
        &dots,
        &pending.document_norms,
    );
    let mut dropped = pending.dropped;
    let mut hits = Vec::with_capacity(scored.len());
    for (hit, item) in scored.into_iter().zip(&pending.ring) {
        let holder = runner.memory.gpu.entry_at_global_slot(item.slot);
        if holder.is_some_and(|holder| holder.entry == item.entry) {
            hits.push(hit);
        } else {
            dropped += 1;
        }
    }
    hits.sort_by(rank_orderSimilarity);
    Ok(ScoredHitResult {
        scored_count: hits.len(),
        dropped_count: dropped,
        hits,
    })
}
