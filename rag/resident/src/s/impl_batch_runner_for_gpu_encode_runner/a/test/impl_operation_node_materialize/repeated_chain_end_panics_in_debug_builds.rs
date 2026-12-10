use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;
use std::string::ToString;

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "completed more than once")]
fn repeated_chain_end_panics_in_debug_builds() {
    let node = node_with(claimed_taskOperation());
    node.set_output("out".to_string()).unwrap();
    node.advance().unwrap();
    let _ = node.advance();
}
