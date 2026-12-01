use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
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
