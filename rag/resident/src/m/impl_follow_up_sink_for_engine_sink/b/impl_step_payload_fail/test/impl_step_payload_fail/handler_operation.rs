use crate::g::continuation_handler::ContinuationHandler;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_operation::NodeOperation;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_task_operation::TestTaskOperation;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn handlerOperation<F>(f: F) -> ContinuationHandler<TestOpOperation, u32, String, String, String>
where
    F: Fn(&String, &TestTaskOperation) -> Vec<NodeOperation> + Send + Sync + 'static,
{
    Arc::new(f)
}
