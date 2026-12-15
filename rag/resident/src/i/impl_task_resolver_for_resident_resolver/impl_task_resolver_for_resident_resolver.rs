use crate::a::resident_resolver::ResidentResolver;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::h::task_resolver::TaskResolver;
use crate::g::task_spec::TaskSpec;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Relaxed;

impl TaskResolver<ResidentTask, StepOutput, ResidentTaskError> for ResidentResolver {
    fn resolve(&self, _task: &ResidentTaskHandle, data: &ResidentTask) -> (TaskId, TaskSpec) {
        (TaskId(self.next.fetch_add(1, Relaxed)), data.spec())
    }
}
