use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::handler_operation::handlerOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::clone::Clone;
use std::string::ToString;

#[test]
fn chain_middle_with_follow_up_nodes_returns_them_without_completing() {
    let node = node_with(claimed_taskOperation())
        .with_ends_chain(false)
        .with_continuation(
            handlerOperation(|_, task| {
                vec![
                    OperationNode::new(TaskId(8), TestOpOperation::new(ResourceKind::Scorer), 1,
                                       false, task.clone(),)
                ]
            }),
        );
    node.set_output("out".to_string()).unwrap();
    assert_eq!(node.advance().unwrap().len(), 1);
    assert_eq!(node.task().state(), TaskState::Claimed);
}
