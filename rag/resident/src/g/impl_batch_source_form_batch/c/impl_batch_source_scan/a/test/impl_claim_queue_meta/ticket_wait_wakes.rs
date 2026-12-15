use crate::c::claim_queue::ClaimQueue;
use crate::g::impl_batch_source_form_batch::c::impl_batch_source_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn ticket_wait_wakes() {
    let q = Arc::new(QQueue::new());
    let t = q.push(0, 0);
    assert_eq!(t.wait(Some(Duration::ZERO)), StateQueue::Pending);
    let q2 = q.clone();
    let h = spawn(move || {
        sleep(Duration::from_millis(30));
        q2.take().unwrap().complete(Ok(1));
    });
    assert_eq!(t.wait(None), StateQueue::Succeeded);
    h.join().unwrap();
}
