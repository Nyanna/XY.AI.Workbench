use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::mem::drop;
use std::option::Option::Some;
use std::string::String;
use std::string::ToString;

#[test]
fn output_handle_outlives_the_node() {
    let node = node_with(new_taskOperation());
    let handle = node.output_handle();
    node.set_output("kept".to_string()).unwrap();
    drop(node);
    assert_eq!(handle.get().map(String::as_str), Some("kept"));
}
