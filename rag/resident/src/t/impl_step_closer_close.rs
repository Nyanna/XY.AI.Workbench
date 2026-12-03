use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_closer::StepCloser;
use std::result::Result;
impl StepCloser {
    /// Finishes the step with `outcome` and counts it, or fails its task. A step whose chain
    /// cannot continue fails with a contract error.
    pub(crate) fn close(
        &self,
        step: &mut ResidentStep,
        outcome: Result<RamData, ResidentTaskError>,
    ) {
        self.close_output(step, outcome.map(StepOutput::Ram));
    }
}
#[cfg(test)]
#[path = "test/impl_step_closer_close.rs"]
mod tests;
