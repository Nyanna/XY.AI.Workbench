use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_operation::NodeOperation;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_task_operation::TestTaskOperation;
use crate::a::resource_kind::ResourceKind::Encoder;

pub(crate) fn node_with(task: TestTaskOperation) -> NodeOperation {
    OperationNode::new(TaskId(7), TestOpOperation::new(Encoder), 42, true, task)
}
