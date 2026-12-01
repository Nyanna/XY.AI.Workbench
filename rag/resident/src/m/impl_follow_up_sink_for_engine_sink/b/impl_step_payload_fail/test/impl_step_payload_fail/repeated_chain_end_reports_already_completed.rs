use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::b::complete_error::CompleteError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node::node;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;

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
