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
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step_fn::fixtureStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node::node;
use std::clone::Clone;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn new_with_empty_rest_keeps_the_flag() {
    let fx = fixtureStep(1);
    let kept: PayloadStep = StepPayload::new(
        node(&fx.task, 0).with_ends_chain(false),
        Arc::clone(&fx.context),
        Vec::new(),
    );
    assert!(! kept.node().ends_chain());
}
