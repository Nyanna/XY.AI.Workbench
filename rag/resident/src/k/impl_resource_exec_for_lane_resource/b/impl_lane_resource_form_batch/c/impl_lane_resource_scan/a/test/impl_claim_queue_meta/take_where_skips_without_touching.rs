use crate::c::claim_queue::ClaimQueue;
use crate::b::item::Item;
#[cfg(test)]
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::c::impl_lane_resource_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;
use std::sync::Arc;

#[test]
fn take_where_skips_without_touching() {
    let q = QQueue::new();
    let t0 = q.push(1, 0);
    let t1 = q.push(2, 0);
    let t2 = q.push(2, 0);
    let c = q.take_where(|m| *m == 2).unwrap();
    assert!(Arc::ptr_eq(& c.ticket().item, & t1.item));
    assert_eq!(t0.state(), StateQueue::Pending);
    assert_eq!(t2.state(), StateQueue::Pending);
    assert!(q.take_where(| m | * m == 9).is_none());
    assert_eq!(q.len(), 2);
    let c0 = q.take().unwrap();
    assert_eq!(* c0.meta(), 1);
}
