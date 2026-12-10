use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::result_of::result_of;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn advance_without_handler_completes_task() {
    let node = node_with(claimed_taskOperation());
    node.set_output("out".to_string()).unwrap();
    assert!(node.advance().unwrap().is_empty());
    assert_eq!(result_of(node.task()), Some(Ok("out".to_string())));
}
