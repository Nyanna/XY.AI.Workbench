#[cfg(test)]
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::c::impl_lane_resource_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;
use std::mem::drop;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn queue_drop_abandons_pending() {
    let q = QQueue::new();
    let t = q.push(5, 0);
    drop(q);
    assert_eq!(t.wait(Some(Duration::from_millis(10))), StateQueue::Abandoned);
    assert_eq!(* t.meta(), 5);
}
