use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::l::engine_step::EngineStep;
use crate::g::index_store::IndexStore;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::o::similarity_step_with::similarity_step_with::similarity_step_with;
use std::option::Option::None;
use std::result::Result;
use crate::a::resident_error::ResidentError;
use std::sync::Arc;
pub(crate) fn similarity_step(
    store: &IndexStore,
    step: &ResidentStep,
) -> Result<RamData, ResidentTaskError> {
    similarity_step_with(store, step, None)
}
