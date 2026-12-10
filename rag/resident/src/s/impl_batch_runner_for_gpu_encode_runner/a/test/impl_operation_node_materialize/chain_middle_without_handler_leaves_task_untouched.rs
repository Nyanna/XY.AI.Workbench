use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;
use std::string::ToString;

#[test]
fn chain_middle_without_handler_leaves_task_untouched() {
    let node = node_with(claimed_taskOperation()).with_ends_chain(false);
    node.set_output("out".to_string()).unwrap();
    assert!(node.advance().unwrap().is_empty());
    assert!(node.advance().unwrap().is_empty());
    assert_eq!(node.task().state(), TaskState::Claimed);
    assert!(node.task().result().is_none());
}
