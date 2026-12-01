#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step::FixtureStep;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::recording_sink::RecordingSink;
use crate::j::impl_step_payload_finish::b::step_error::StepError;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::fixture_step_fn::fixtureStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::handler_step::handlerStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node::node;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::Index;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn finish_submits_run_time_nodes_after_registering_them() {
    let fx = fixtureStep(1);
    let n = node(&fx.task, 0)
        .with_continuation(
            handlerStep(|_, task| {
                vec![
                    OperationNode::new(TaskId(1), TestOpStep::new(), 10, false, task
                    .clone()), OperationNode::new(TaskId(1), TestOpStep::new(), 11, false,
                                                  task.clone()),
                ]
            }),
        );
    let mut payload = StepPayload::new(n, Arc::clone(&fx.context), Vec::new());
    let sink = RecordingSink::new(&fx.context);
    let report = payload.finish("out".to_string(), &sink).unwrap();
    assert_eq!(report.follow_ups, 2);
    assert!(! report.task_finished);
    assert_eq!(* sink.open_at_submit.lock().unwrap(), vec![3, 3]);
    assert_eq!(fx.context.open_operations(), 2);
    let items = sink.items.lock().unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(| (placement, _) | placement.is_none()));
    assert_eq!(* items[0].1.node().input(), 10);
    assert!(! items[0].1.node().ends_chain());
    assert!(items[1].1.node().ends_chain());
    assert!(fx.task.result().is_none());
}
