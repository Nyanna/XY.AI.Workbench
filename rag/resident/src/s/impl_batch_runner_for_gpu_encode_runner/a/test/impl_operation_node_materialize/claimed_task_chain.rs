use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_chain::TestTaskChain;
use std::default::Default;
use std::string::ToString;

pub(crate) fn claimed_taskChain() -> TestTaskChain {
    let task = Task::new("data".to_string(), TaskParams::default());
    task.claim().unwrap();
    task
}
