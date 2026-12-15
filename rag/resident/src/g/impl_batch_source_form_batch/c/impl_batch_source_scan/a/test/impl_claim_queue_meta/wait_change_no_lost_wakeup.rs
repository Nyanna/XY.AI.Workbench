use crate::a::channel::Channel;
use crate::g::impl_batch_source_form_batch::c::impl_batch_source_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::c::ticket::Ticket;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use crate::a::channel::Channel::Available;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn wait_change_no_lost_wakeup() {
    let q = Arc::new(QQueue::new());
    let seen = q.epoch(Available);
    assert_eq!(q.wait_change(Channel::Available, seen, Some(Duration::ZERO)), seen);
    let q2 = q.clone();
    let h = spawn(move || {
        sleep(Duration::from_millis(30));
        q2.push(0, 0);
    });
    let now = q.wait_change(Available, seen, None);
    assert_ne!(now, seen);
    h.join().unwrap();
}
