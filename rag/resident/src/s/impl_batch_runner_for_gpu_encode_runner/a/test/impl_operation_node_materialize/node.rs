#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_step::NodeStep;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_step::TestTaskStep;
use std::clone::Clone;

pub(crate) fn node(task: &TestTaskStep, input: u32) -> NodeStep {
    OperationNode::new(TaskId(1), TestOpStep::new(), input, false, task.clone())
}
