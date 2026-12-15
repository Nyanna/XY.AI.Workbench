use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::vec::Vec;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn acquire_wait_serves_more_threads_than_slots() {
    let r = Arc::new(StagingRing::new(2, 1).unwrap());
    let handles: Vec<_> = (0..16)
        .map(|_| {
            let r = r.clone();
            spawn(move || {
                let s = r.acquire_wait().unwrap();
                sleep(Duration::from_millis(5));
                r.release(s).unwrap();
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(r.in_flight_count(), 0);
    assert!(r.acquire().is_ok());
}
