use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step::FixtureStep;
use crate::a::follow_up_sink::FollowUpSink;
use crate::g::operation_node::OperationNode;
use crate::d::queue::Queue;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::queue_sink::QueueSink;
use crate::j::impl_step_payload_finish::b::step_error::StepError;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::chain_step::chainStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step_fn::fixtureStep;
use std::convert::From;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn planned_chain_is_released_step_by_step() {
    let fx = fixtureStep(1);
    let sink = QueueSink { queue: Queue::new() };
    sink.submit(Some(0), chainStep(&fx, 3));
    assert_eq!(sink.queue.len(), 1);
    for i in 0..3u32 {
        let mut claim = sink.queue.take().expect("a runnable step");
        let mut payload = claim.take_payload().unwrap();
        assert_eq!(* payload.node().input(), i);
        let report = payload.finish(format!("out{i}"), &sink).unwrap();
        claim.complete(Ok(()));
        assert_eq!(report.task_finished, i == 2);
        assert_eq!(report.discarded, false);
        assert_eq!(sink.queue.len(), usize::from(i < 2));
    }
    assert_eq!(
        fx.task.result().map(| r | r.ok().cloned()), Some(Some("out2".to_string()))
    );
    assert_eq!(fx.context.open_operations(), 0);
}
