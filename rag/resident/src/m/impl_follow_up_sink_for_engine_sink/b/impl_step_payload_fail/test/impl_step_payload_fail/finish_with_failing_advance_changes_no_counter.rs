use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::b::complete_error::CompleteError;
use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::recording_sink::RecordingSink;
use crate::j::impl_step_payload_finish::b::step_error::StepError;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_task_step::TestTaskStep;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node::node;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn finish_with_failing_advance_changes_no_counter() {
    let task: TestTaskStep = Task::new("data".to_string(), TaskParams::default());
    let context = TaskContext::new(TaskId(1), 0, 1);
    let mut payload = StepPayload::new(node(&task, 0), Arc::clone(&context), Vec::new());
    let sink = RecordingSink::new(&context);
    assert_eq!(
        payload.finish("out".to_string(), & sink).err(),
        Some(StepError::Advance(AdvanceError::Complete(CompleteError::NotClaimed(TaskState::Enqueued))))
    );
    assert_eq!(context.open_operations(), 1);
    assert!(sink.items.lock().unwrap().is_empty());
}
