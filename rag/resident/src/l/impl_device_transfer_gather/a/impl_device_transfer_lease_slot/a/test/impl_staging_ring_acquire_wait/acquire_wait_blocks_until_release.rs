use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn acquire_wait_blocks_until_release() {
    let r = Arc::new(StagingRing::new(1, 1).unwrap());
    let s = r.acquire().unwrap();
    let done = Arc::new(AtomicBool::new(false));
    let (r2, done2) = (r.clone(), done.clone());
    let h = spawn(move || {
        let got = r2.acquire_wait();
        done2.store(true, SeqCst);
        got
    });
    sleep(Duration::from_millis(50));
    assert!(! done.load(std::sync::atomic::Ordering::SeqCst));
    r.release(s).unwrap();
    assert_eq!(h.join().unwrap(), Ok(SlotId(0)));
}
