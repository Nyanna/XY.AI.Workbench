#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_step::NodeStep;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_task_step::TestTaskStep;
use std::clone::Clone;

pub(crate) fn node(task: &TestTaskStep, input: u32) -> NodeStep {
    OperationNode::new(TaskId(1), TestOpStep::new(), input, false, task.clone())
}
