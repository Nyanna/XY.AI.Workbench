use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn acquire_wait_follows_a_slot_that_starts_a_transfer() {
    let r = Arc::new(StagingRing::new(2, 1).unwrap());
    let s0 = r.acquire().unwrap();
    let _s1 = r.acquire().unwrap();
    let r2 = r.clone();
    let h = spawn(move || r2.acquire_wait());
    sleep(Duration::from_millis(50));
    let (e, c) = Event::mock();
    r.begin_transfer(s0, e).unwrap();
    sleep(Duration::from_millis(50));
    c.complete();
    assert_eq!(h.join().unwrap(), Ok(s0));
}
