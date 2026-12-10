use crate::q::engine_builder::EngineBuilder;
use crate::l::engine_step::EngineStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;

pub(crate) type ResidentEngineBuilder = EngineBuilder<
    ResidentTask,
    StepOutput,
    ResidentTaskError,
    EngineStep<ResidentTask, ResidentTaskError>,
    (),
    (),
>;

#[cfg(test)]
#[path = "test/resident_engine_builder.rs"]
mod tests;
