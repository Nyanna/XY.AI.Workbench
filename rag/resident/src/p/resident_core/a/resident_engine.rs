use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;

pub(crate) type ResidentEngine = Engine<
    ResidentTask,
    StepOutput,
    ResidentTaskError,
    EngineStep<ResidentTask, ResidentTaskError>,
    (),
    (),
>;
