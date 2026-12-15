use crate::l::engine_step::EngineStep;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use std::result::Result;
use crate::f::step_output::StepOutput::Ram;

impl StepCloser {
    /// Finishes the step with `outcome` and counts it, or fails its task. A step whose chain
    /// cannot continue fails with a contract error.
    pub(crate) fn close(
        &self,
        step: &mut ResidentStep,
        outcome: Result<RamData, ResidentTaskError>,
    ) {
        self.close_output(step, outcome.map(Ram));
    }
}
