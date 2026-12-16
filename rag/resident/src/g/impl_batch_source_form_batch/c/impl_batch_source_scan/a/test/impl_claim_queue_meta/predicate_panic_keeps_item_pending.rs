use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use crate::c::claim_queue::ClaimQueue;
use crate::g::impl_batch_source_form_batch::c::impl_batch_source_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;

#[test]
fn predicate_panic_keeps_item_pending() {
    let q = QQueue::new();
    let t = q.push(0, 0);
    let r = catch_unwind(
        AssertUnwindSafe(|| {
            q.take_where(|_| panic!("boom"));
        }),
    );
    assert!(r.is_err());
    assert_eq!(t.state(), StateQueue::Pending);
    assert!(q.take().is_some());
}
