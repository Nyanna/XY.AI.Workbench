use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;

#[test]
fn set_output_is_write_once() {
    let node = node_with(new_taskOperation());
    assert_eq!(node.set_output("first".to_string()), Ok(()));
    assert_eq!(node.set_output("second".to_string()), Err("second".to_string()));
    assert_eq!(node.output().map(String::as_str), Some("first"));
    assert!(node.task().result().is_none());
}
