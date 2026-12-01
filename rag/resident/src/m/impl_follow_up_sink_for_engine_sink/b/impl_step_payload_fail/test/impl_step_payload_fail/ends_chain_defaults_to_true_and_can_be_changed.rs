use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;

#[test]
fn ends_chain_defaults_to_true_and_can_be_changed() {
    let mut node = node_with(new_taskOperation());
    assert!(node.ends_chain());
    node.set_ends_chain(false);
    assert!(! node.ends_chain());
    let node = node.with_ends_chain(true);
    assert!(node.ends_chain());
    assert!(! node.with_ends_chain(false).ends_chain());
}
