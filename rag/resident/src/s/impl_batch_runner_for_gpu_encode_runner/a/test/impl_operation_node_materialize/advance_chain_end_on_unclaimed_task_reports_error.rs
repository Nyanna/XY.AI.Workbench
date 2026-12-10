use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::b::complete_error::CompleteError;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn advance_chain_end_on_unclaimed_task_reports_error() {
    let node = node_with(new_taskOperation());
    node.set_output("out".to_string()).unwrap();
    assert_eq!(
        node.advance().err(),
        Some(AdvanceError::Complete(CompleteError::NotClaimed(TaskState::Enqueued)))
    );
}
