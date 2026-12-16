use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::device_class::DeviceClass;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::m::gpu_manager::GpuManager;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::hit_result::HitResult;
use crate::o::index_memory::IndexMemory;
use crate::e::pending_score::PendingScore;
use crate::b::resident_task_error::ResidentTaskError;
use crate::b::ring_entry::RingEntry;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::a::scoring::Scoring;
use crate::n::step_closer::StepCloser;
use crate::c::op_error::op_error;
use crate::c::rank_order_similarity::rank_orderSimilarity;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::settle_score::a::scored_hits::scored_hits;
use crate::a::operation_kind::OperationKind::Similarity;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Fn;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

/// Reads the scores of a completed launch, assigns the slots to their entries and ranks the hits.
/// A slot that no longer holds the entry it was launched for has been reused in the meantime;
/// its hit is dropped. The workspace region stays with the caller.
pub(crate) fn settle_score(
    runner: &GpuScoreRunner,
    pending: &PendingScore,
) -> Result<ScoredHitResult, ResidentTaskError> {
    let fail = |reason: String| {
        op_error(runner.closer.device, Similarity, reason)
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
