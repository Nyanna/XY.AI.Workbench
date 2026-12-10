use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_operation::TestTaskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::new_task_operation::new_taskOperation;

pub(crate) fn claimed_taskOperation() -> TestTaskOperation {
    let task = new_taskOperation();
    task.claim().unwrap();
    task
}
