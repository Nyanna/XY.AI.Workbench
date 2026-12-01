use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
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
use std::ops::Index;
use std::string::ToString;

#[test]
fn advance_with_follow_up_nodes_does_not_complete_task() {
    let node = node_with(claimed_taskOperation())
        .with_continuation(
            handlerOperation(|out, task| {
                assert_eq!(out, "out");
                vec![
                    OperationNode::new(TaskId(8), TestOpOperation::new(ResourceKind::Scorer), 1,
                                       false, task.clone()), OperationNode::new(TaskId(9),
                                                                                TestOpOperation::new(ResourceKind::Index), 2, true, task.clone()),
                ]
            }),
        );
    node.set_output("out".to_string()).unwrap();
    let next = node.advance().unwrap();
    assert_eq!(next.len(), 2);
    assert_eq!(* next[0].input(), 1);
    assert!(! next[0].materialize());
    assert_eq!(* next[1].input(), 2);
    assert!(next[1].output().is_none());
    assert_eq!(node.task().state(), TaskState::Claimed);
    assert!(node.task().result().is_none());
}
