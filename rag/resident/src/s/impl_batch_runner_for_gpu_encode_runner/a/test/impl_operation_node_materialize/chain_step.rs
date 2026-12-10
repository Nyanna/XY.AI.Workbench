#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step::FixtureStep;
use crate::g::operation_node::OperationNode;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::payload_step::PayloadStep;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node::node;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::steps_step::stepsStep;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn chainStep(fx: &FixtureStep, len: u32) -> PayloadStep {
    StepPayload::new(node(&fx.task, 0), Arc::clone(&fx.context), stepsStep(fx, 1..len))
}
