use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::clone::Clone;
use std::option::Option::Some;
use std::string::String;
use std::string::ToString;

#[test]
fn successor_reads_predecessor_output_through_its_input() {
    type Chained = OperationNode<TestOpOperation, OutputHandle<String>, String, String, String>;
    let task = claimed_taskOperation();
    let first = node_with(task.clone()).with_ends_chain(false);
    let second: Chained = OperationNode::new(
        TaskId(7),
        TestOpOperation::new(ResourceKind::Scorer),
        first.output_handle(),
        true,
        task,
    );
    assert!(second.input().get().is_none());
    first.set_output("from first".to_string()).unwrap();
    assert_eq!(second.input().get().map(String::as_str), Some("from first"));
}
