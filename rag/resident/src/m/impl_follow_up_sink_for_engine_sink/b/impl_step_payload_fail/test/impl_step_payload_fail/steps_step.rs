#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step::FixtureStep;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node::node;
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
