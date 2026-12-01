use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::result_of::result_of;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn only_the_last_of_three_nodes_completes_the_task() {
    let task = claimed_taskOperation();
    let make = |ends: bool| {
        OperationNode::new(
            TaskId(7),
            TestOpOperation::new(ResourceKind::Encoder),
            0,
            false,
            task.clone(),
            )
            .with_ends_chain(ends)
    };
    let nodes = [make(false), make(false), make(true)];
    for (i, node) in nodes.iter().enumerate() {
        node.set_output(format!("out{i}")).unwrap();
        node.advance().unwrap();
        if i < 2 {
            assert!(task.result().is_none());
        }
    }
    assert_eq!(result_of(& task), Some(Ok("out2".to_string())));
}
