use crate::b::claim_error_task::ClaimErrorTask;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step::FixtureStep;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::a::task_params::TaskParams;
use std::default::Default;
use std::string::ToString;

pub(crate) fn fixtureStep(open: usize) -> FixtureStep {
    let task = Task::new("data".to_string(), TaskParams::default());
    task.claim().unwrap();
    FixtureStep {
        task,
        context: TaskContext::new(TaskId(1), 0, open),
    }
}
