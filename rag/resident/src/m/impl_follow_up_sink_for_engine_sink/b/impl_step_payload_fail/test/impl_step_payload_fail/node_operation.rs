use crate::g::operation_node::OperationNode;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
use std::string::String;

pub(crate) type NodeOperation = OperationNode<TestOpOperation, u32, String, String, String>;
