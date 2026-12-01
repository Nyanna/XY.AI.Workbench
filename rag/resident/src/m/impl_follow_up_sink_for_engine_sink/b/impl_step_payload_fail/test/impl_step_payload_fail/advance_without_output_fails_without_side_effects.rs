use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::handler_operation::handlerOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn advance_without_output_fails_without_side_effects() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    let node = node_with(claimed_taskOperation())
        .with_continuation(
            handlerOperation(move |_, _| {
                counter.fetch_add(1, Ordering::SeqCst);
                Vec::new()
            }),
        );
    assert_eq!(node.advance().err(), Some(AdvanceError::OutputNotSet));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(node.task().state(), TaskState::Claimed);
}
