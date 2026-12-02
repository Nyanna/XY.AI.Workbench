use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;

// Type parameters of the resident engine:
// D = ResidentTask, T = StepOutput (fixed by EnginePayload), E = ResidentTaskError (Clone is
// required by StepPayload::fail), V = EngineStep<D, E> (satisfies V: From<EngineStep<D, E>>).
// R = OE = (): they are the ticket result and error of the operations queues; the engine path
// completes tasks through Task and the step sink, so tickets carry nothing.

pub(crate) type ResidentStep = EngineStep<ResidentTask, ResidentTaskError>;

pub(crate) type ResidentTaskHandle = Task<ResidentTask, StepOutput, ResidentTaskError>;

pub(crate) type ResidentLateSink = LateSink<ResidentTask, ResidentTaskError>;

pub(crate) type ResidentEngineBuilder = EngineBuilder<
    ResidentTask,
    StepOutput,
    ResidentTaskError,
    EngineStep<ResidentTask, ResidentTaskError>,
    (),
    (),
>;

pub(crate) type ResidentEngine = Engine<
    ResidentTask,
    StepOutput,
    ResidentTaskError,
    EngineStep<ResidentTask, ResidentTaskError>,
    (),
    (),
>;

#[cfg(test)]
#[path = "test/resident_engine_types.rs"]
mod tests;
