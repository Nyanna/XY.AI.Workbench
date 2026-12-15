use crate::a::channel::Channel;
use crate::c::claim_queue::ClaimQueue;
use crate::g::impl_batch_source_form_batch::c::impl_batch_source_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_take_result::a::result_error_queue::ResultErrorQueue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;
use std::mem::drop;
use std::result::Result::Err;
use crate::a::channel::Channel::Completed;

#[test]
fn dropped_claim_is_abandoned() {
    let q = QQueue::new();
    let t = q.push(0, 0);
    let e = q.epoch(Completed);
    drop(q.take().unwrap());
    assert_eq!(t.state(), StateQueue::Abandoned);
    assert_eq!(t.take_result(), Err(ResultErrorQueue::Abandoned));
    assert_ne!(q.epoch(Channel::Completed), e);
}
