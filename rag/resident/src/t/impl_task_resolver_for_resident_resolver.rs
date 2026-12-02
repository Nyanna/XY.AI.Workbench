use crate::a::task_id::TaskId;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
use crate::h::task_resolver::TaskResolver;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_resolver::ResidentResolver;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use std::sync::atomic::Ordering;

impl TaskResolver<ResidentTask, StepOutput, ResidentTaskError> for ResidentResolver {
    fn resolve(&self, _task: &ResidentTaskHandle, data: &ResidentTask) -> (TaskId, TaskSpec) {
        (TaskId(self.next.fetch_add(1, Ordering::Relaxed)), data.spec())
    }
}

#[cfg(test)]
#[path = "test/impl_task_resolver_for_resident_resolver.rs"]
mod tests;
