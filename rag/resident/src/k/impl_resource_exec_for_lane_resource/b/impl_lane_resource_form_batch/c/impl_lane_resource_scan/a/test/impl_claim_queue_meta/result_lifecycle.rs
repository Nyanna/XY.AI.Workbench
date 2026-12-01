use crate::c::claim_queue::ClaimQueue;
#[cfg(test)]
use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_form_batch::c::impl_lane_resource_scan::a::impl_claim_queue_meta::tests::q_queue::QQueue;
use crate::d::queue::Queue;
use crate::d::impl_ticket_take_result::a::result_error_queue::ResultErrorQueue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::c::ticket::Ticket;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn result_lifecycle() {
    let q = QQueue::new();
    let t = q.push(0, 0);
    assert_eq!(t.take_result(), Err(ResultErrorQueue::NotReady));
    let c = q.take().unwrap();
    assert_eq!(t.state(), StateQueue::Running);
    c.complete(Ok(7));
    assert_eq!(t.state(), StateQueue::Succeeded);
    assert_eq!(t.take_result(), Ok(Ok(7)));
    assert_eq!(t.take_result(), Err(ResultErrorQueue::Taken));
    let t = q.push(0, 0);
    q.take().unwrap().complete(Err("bad".to_string()));
    assert_eq!(t.state(), StateQueue::Failed);
    assert_eq!(t.take_result(), Ok(Err("bad".to_string())));
}
