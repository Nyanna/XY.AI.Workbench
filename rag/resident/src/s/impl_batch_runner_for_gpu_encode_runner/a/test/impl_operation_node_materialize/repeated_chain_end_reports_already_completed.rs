use crate::o::impl_step_closer_close_output::a::advance_error::AdvanceError;
use crate::b::complete_error::CompleteError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node::node;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;

#[cfg(not(debug_assertions))]
#[test]
fn repeated_chain_end_reports_already_completed() {
    let node = node_with(claimed_taskOperation());
    node.set_output("out".to_string()).unwrap();
    node.advance().unwrap();
    assert_eq!(
        node.advance().err(),
        Some(AdvanceError::Complete(CompleteError::NotClaimed(TaskState::Completed)))
    );
}
