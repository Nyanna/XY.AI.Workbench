#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step::FixtureStep;
use crate::g::operation_node::OperationNode;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::payload_step::PayloadStep;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_error::TaskError;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::chain_step::chainStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step_fn::fixtureStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node::node;
use std::clone::Clone;
use std::option::Option::Some;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn first_fail_completes_the_task_and_drops_the_rest() {
    let fx = fixtureStep(2);
    let mut first = chainStep(&fx, 3);
    let mut second: PayloadStep = StepPayload::new(
        node(&fx.task, 9),
        Arc::clone(&fx.context),
        Vec::new(),
    );
    let calls = AtomicUsize::new(0);
    let report = first
        .fail(
            "err".to_string(),
            || {
                calls.fetch_add(1, Ordering::SeqCst);
                0
            },
        );
    assert!(! report.task_finished);
    assert!(first.rest().is_empty());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(fx.task.state(), TaskState::Completed);
    assert!(fx.task.result().unwrap().is_err());
    assert_eq!(fx.context.open_operations(), 1);
    let report = second.fail("later".to_string(), || 0);
    assert!(! report.task_finished);
    assert_eq!(fx.context.open_operations(), 0);
    assert_eq!(fx.context.first_error().map(String::as_str), Some("err"));
}
