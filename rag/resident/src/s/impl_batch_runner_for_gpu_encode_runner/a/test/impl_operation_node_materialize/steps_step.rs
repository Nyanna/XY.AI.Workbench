#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step::FixtureStep;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node::node;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;

pub(crate) fn stepsStep(
    fx: &FixtureStep,
    range: std::ops::Range<u32>,
) -> Vec<PlannedStep<u32, TestOpStep, u32, String, String, String>> {
    range
        .map(|i| PlannedStep {
            placement: i,
            node: node(&fx.task, i),
        })
        .collect()
}
