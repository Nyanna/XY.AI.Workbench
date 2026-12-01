use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::handler_operation::handlerOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::clone::Clone;
use std::ops::Index;
use std::string::ToString;

#[test]
fn latest_handler_wins() {
    let mut node = node_with(claimed_taskOperation());
    node.set_continuation(
        handlerOperation(|_, task| {
            vec![
                OperationNode::new(TaskId(1), TestOpOperation::new(ResourceKind::Tokenizer), 1,
                                   false, task.clone(),)
            ]
        }),
    );
    assert!(node.has_continuation());
    node.set_continuation(
        handlerOperation(|_, task| {
            vec![
                OperationNode::new(TaskId(2), TestOpOperation::new(ResourceKind::Tokenizer), 2,
                                   false, task.clone(),)
            ]
        }),
    );
    node.set_output("out".to_string()).unwrap();
    let next = node.advance().unwrap();
    assert_eq!(* next[0].input(), 2);
}
