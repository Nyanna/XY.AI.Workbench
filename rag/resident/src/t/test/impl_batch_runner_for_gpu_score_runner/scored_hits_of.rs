use crate::c::scored_hit_result::ScoredHitResult;
use crate::d::ram_data::RamData;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_fixtures::task_output::task_output;

/// The scored hit result a finished Similarity task produced.
pub(crate) fn scored_hits_of(task: &ResidentTaskHandle) -> ScoredHitResult {
    match task_output(task) {
        Ok(RamData::ScoredHitResult(scored)) => scored,
        other => panic!("similarity must yield a scored hit result, got {other:?}"),
    }
}
