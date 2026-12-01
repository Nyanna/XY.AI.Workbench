use crate::c::claim_queue::ClaimQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::filled_queue::filled_queue;
use crate::f::withdraw_pending::withdraw_pending;
use std::mem::drop;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn withdraw_pending_removes_only_matching_pending_items() {
    let (queue, tickets) = filled_queue();
    let claimed = queue.take_where(|m| *m == 1).unwrap();
    assert_eq!(withdraw_pending(& queue, | m | * m == 1), 2);
    assert_eq!(tickets[0].state(), StateQueue::Running);
    assert_eq!(tickets[2].state(), StateQueue::Abandoned);
    assert_eq!(tickets[4].state(), StateQueue::Abandoned);
    assert_eq!(queue.len(), 2);
    assert_eq!(withdraw_pending(& queue, | m | * m == 1), 0);
    let mut first = queue.take().unwrap();
    let mut second = queue.take().unwrap();
    assert_eq!(first.take_payload(), Some(1));
    assert_eq!(second.take_payload(), Some(3));
    drop(claimed);
}
