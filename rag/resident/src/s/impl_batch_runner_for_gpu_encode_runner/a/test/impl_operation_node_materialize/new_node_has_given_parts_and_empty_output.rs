use crate::b::has_operation_kind::HasOperationKind;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;

#[test]
fn new_node_has_given_parts_and_empty_output() {
    let node = node_with(new_taskOperation());
    assert_eq!(* node.input(), 42);
    assert!(node.materialize());
    assert_eq!(node.task_id(), TaskId(7));
    assert_eq!(node.operation().operation_kind(), OperationKind::Embedding);
    assert!(node.output().is_none());
    assert!(! node.has_continuation());
    assert!(node.ends_chain());
    assert_eq!(node.task().state(), TaskState::Enqueued);
}
