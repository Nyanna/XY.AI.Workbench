use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::clone::Clone;
use std::option::Option::Some;
use std::string::String;
use std::string::ToString;

#[test]
fn output_handle_follows_the_output_cell() {
    let node = node_with(new_taskOperation());
    let handle = node.output_handle();
    let clone = handle.clone();
    assert!(handle.get().is_none());
    assert!(! handle.is_set());
    node.set_output("first".to_string()).unwrap();
    assert_eq!(handle.get(), node.output());
    assert_eq!(clone.get().map(String::as_str), Some("first"));
    assert!(clone.is_set());
    assert!(node.set_output("second".to_string()).is_err());
    assert_eq!(handle.get().map(String::as_str), Some("first"));
}
