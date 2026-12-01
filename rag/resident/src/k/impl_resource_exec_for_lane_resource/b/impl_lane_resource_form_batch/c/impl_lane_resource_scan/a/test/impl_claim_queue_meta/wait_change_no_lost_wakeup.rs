use crate::a::channel::Channel;
#[cfg(test)]
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::c::impl_lane_resource_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::c::ticket::Ticket;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[test]
fn wait_change_no_lost_wakeup() {
    let q = Arc::new(QQueue::new());
    let seen = q.epoch(Channel::Available);
    assert_eq!(q.wait_change(Channel::Available, seen, Some(Duration::ZERO)), seen);
    let q2 = q.clone();
    let h = thread::spawn(move || {
        thread::sleep(Duration::from_millis(30));
        q2.push(0, 0);
    });
    let now = q.wait_change(Channel::Available, seen, None);
    assert_ne!(now, seen);
    h.join().unwrap();
}
