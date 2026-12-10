use crate::l::late_sink::LateSink;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::i::write_plan_registry::WritePlanRegistry;

/// Builds the step chain of a resident task. `late` is bound to the engine sink after start.
pub(crate) struct ResidentValues {
    pub(crate) late: LateSink<ResidentTask, ResidentTaskError>,
    pub(crate) plans: WritePlanRegistry,
}
