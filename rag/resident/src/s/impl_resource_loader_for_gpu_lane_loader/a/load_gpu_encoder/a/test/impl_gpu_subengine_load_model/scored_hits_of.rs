use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::d::ram_data::RamData::ScoredHitResult as RamDataScoredHitResult;
use std::result::Result::Ok;

/// The scored hit result a finished Similarity task produced.
pub(crate) fn scored_hits_of(task: &ResidentTaskHandle) -> ScoredHitResult {
    match task_output(task) {
        Ok(RamDataScoredHitResult(scored)) => scored,
        other => panic!("similarity must yield a scored hit result, got {other:?}"),
    }
}
