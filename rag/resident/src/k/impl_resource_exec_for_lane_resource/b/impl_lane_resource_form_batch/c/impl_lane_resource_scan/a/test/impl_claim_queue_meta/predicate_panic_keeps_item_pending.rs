use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::c::impl_lane_resource_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;

#[test]
fn predicate_panic_keeps_item_pending() {
    let q = QQueue::new();
    let t = q.push(0, 0);
    let r = std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| {
            q.take_where(|_| panic!("boom"));
        }),
    );
    assert!(r.is_err());
    assert_eq!(t.state(), StateQueue::Pending);
    assert!(q.take().is_some());
}
