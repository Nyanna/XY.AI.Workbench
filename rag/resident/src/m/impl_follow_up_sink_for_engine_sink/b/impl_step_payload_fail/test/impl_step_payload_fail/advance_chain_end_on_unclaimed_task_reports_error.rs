use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::b::complete_error::CompleteError;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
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
