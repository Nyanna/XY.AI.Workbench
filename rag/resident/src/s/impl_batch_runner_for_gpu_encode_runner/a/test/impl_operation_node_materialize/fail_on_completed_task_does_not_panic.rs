use crate::b::complete_error::CompleteError;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step::FixtureStep;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::chain_step::chainStep;
#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::fixture_step_fn::fixtureStep;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn fail_on_completed_task_does_not_panic() {
    let fx = fixtureStep(1);
    fx.task.complete(Ok("done".to_string())).unwrap();
    let mut payload = chainStep(&fx, 1);
    payload.fail("err".to_string(), || 0);
    assert_eq!(fx.task.state(), TaskState::Completed);
    assert_eq!(fx.context.open_operations(), 0);
}
