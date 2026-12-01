#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step::FixtureStep;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use crate::b::task_context::TaskContext;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::chain_step::chainStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step_fn::fixtureStep;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn replace_rest_returns_old_rest_and_updates_flag() {
    let fx = fixtureStep(1);
    let mut payload = chainStep(&fx, 3);
    assert_eq!(payload.rest().len(), 2);
    let old = payload.replace_rest(Vec::new());
    assert_eq!(old.len(), 2);
    assert_eq!(old[0].placement, 1);
    assert!(payload.rest().is_empty());
    assert!(payload.node().ends_chain());
    let none = payload.replace_rest(old);
    assert!(none.is_empty());
    assert_eq!(payload.rest().len(), 2);
    assert!(! payload.node().ends_chain());
    assert_eq!(fx.context.open_operations(), 1);
}
