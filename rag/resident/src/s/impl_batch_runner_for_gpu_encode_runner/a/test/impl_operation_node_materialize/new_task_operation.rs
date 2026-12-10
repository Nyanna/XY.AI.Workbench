use crate::f::task::Task;
use crate::a::task_params::TaskParams;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_operation::TestTaskOperation;
use std::default::Default;
use std::string::ToString;

pub(crate) fn new_taskOperation() -> TestTaskOperation {
    Task::new("data".to_string(), TaskParams::default())
}
