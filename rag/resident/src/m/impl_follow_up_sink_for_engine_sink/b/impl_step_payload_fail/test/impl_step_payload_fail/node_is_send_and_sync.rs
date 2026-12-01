#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_operation::NodeOperation;
use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
use std::marker::Send;
use std::marker::Sync;
use std::string::String;

#[test]
fn node_is_send_and_sync() {
    fn assert_send_sync<X: Send + Sync>() {}
    assert_send_sync::<NodeOperation>();
    assert_send_sync::<OutputHandle<String>>();
}
