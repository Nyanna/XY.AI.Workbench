#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step::FixtureStep;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::recording_sink::RecordingSink;
use crate::o::impl_step_closer_close_output::b::step_error::StepError;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::b::task_context::TaskContext;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::chain_step::chainStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step_fn::fixtureStep;
use std::string::ToString;

#[test]
fn finish_on_cancelled_context_discards_the_result() {
    let fx = fixtureStep(1);
    fx.context.fail("boom".to_string());
    let mut payload = chainStep(&fx, 3);
    let sink = RecordingSink::new(&fx.context);
    let report = payload.finish("out".to_string(), &sink).unwrap();
    assert!(report.discarded);
    assert_eq!(report.follow_ups, 0);
    assert!(payload.node().output().is_none());
    assert!(payload.rest().is_empty());
    assert!(sink.items.lock().unwrap().is_empty());
    assert_eq!(fx.context.open_operations(), 0);
}
