#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::context_type::Context;
use crate::d::queue::Queue;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::filled_queue::filled_queue;
use crate::g::withdraw_planned::withdraw_planned;
use std::sync::Arc;

#[test]
fn withdraw_planned_reduces_open_operations() {
    let (queue, _tickets) = filled_queue();
    let context: Arc<Context> = TaskContext::new(TaskId(1), 0, 4);
    assert_eq!(withdraw_planned(& queue, | m | * m == 1, & context), 3);
    assert_eq!(context.open_operations(), 1);
    assert_eq!(queue.len(), 2);
}
