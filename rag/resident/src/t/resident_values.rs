use crate::l::late_sink::LateSink;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::write_plan_registry::WritePlanRegistry;

/// Builds the step chain of a resident task. `late` is bound to the engine sink after start.
pub(crate) struct ResidentValues {
    pub(crate) late: LateSink<ResidentTask, ResidentTaskError>,
    pub(crate) plans: WritePlanRegistry,
}
