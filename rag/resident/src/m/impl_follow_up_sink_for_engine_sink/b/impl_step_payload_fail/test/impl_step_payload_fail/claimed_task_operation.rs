use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_task_operation::TestTaskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;

pub(crate) fn claimed_taskOperation() -> TestTaskOperation {
    let task = new_taskOperation();
    task.claim().unwrap();
    task
}
