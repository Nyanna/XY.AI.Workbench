use crate::l::engine_step::EngineStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;

pub(crate) type ResidentStep = EngineStep<ResidentTask, ResidentTaskError>;
