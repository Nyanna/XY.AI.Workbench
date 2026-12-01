#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_operation::NodeOperation;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_task_operation::TestTaskOperation;

pub(crate) fn node_with(task: TestTaskOperation) -> NodeOperation {
    OperationNode::new(TaskId(7), TestOpOperation::new(ResourceKind::Encoder), 42, true, task)
}
