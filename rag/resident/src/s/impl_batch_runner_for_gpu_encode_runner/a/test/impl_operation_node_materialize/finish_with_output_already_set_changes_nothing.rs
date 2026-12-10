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
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn finish_with_output_already_set_changes_nothing() {
    let fx = fixtureStep(1);
    let mut payload = chainStep(&fx, 3);
    payload.node().set_output("early".to_string()).unwrap();
    let sink = RecordingSink::new(&fx.context);
    assert_eq!(
        payload.finish("late".to_string(), & sink).err(),
        Some(StepError::OutputAlreadySet)
    );
    assert_eq!(payload.rest().len(), 2);
    assert_eq!(fx.context.open_operations(), 1);
    assert!(sink.items.lock().unwrap().is_empty());
}
