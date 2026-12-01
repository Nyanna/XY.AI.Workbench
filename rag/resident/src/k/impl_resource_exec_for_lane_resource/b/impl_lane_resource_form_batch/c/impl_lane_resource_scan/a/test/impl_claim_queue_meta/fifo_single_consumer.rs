use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::c::impl_lane_resource_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::c::ticket::Ticket;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn fifo_single_consumer() {
    let q = QQueue::new();
    for i in 0..100 {
        q.push(i, i * 2);
    }
    assert_eq!(q.len(), 100);
    for i in 0..100 {
        let mut c = q.take().unwrap();
        assert_eq!(* c.meta(), i);
        assert_eq!(c.take_payload(), Some(i * 2));
        assert_eq!(c.take_payload(), None);
        c.complete(Ok(i));
    }
    assert!(q.take().is_none());
    assert!(q.is_empty());
}
