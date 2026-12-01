use crate::b::claim_error_task::ClaimErrorTask;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step::FixtureStep;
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
