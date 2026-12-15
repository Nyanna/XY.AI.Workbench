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
fn acquire_blocks_until_complete() {
    let r = Arc::new(StagingRing::new(1, 1).unwrap());
    let s = r.acquire().unwrap();
    let (e, c) = Event::mock();
    r.begin_transfer(s, e).unwrap();
    let r2 = r.clone();
    let h = spawn(move || r2.acquire());
    sleep(Duration::from_millis(50));
    assert_eq!(r.in_flight_count(), 1);
    c.complete();
    assert_eq!(h.join().unwrap(), Ok(SlotId(0)));
}
