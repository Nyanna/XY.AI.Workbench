use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::thread;
use std::hint::spin_loop;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;
use std::thread::spawn;

#[test]
fn host_writes_visible_after_ack() {
    let (mut db, c, a) = setupDoorbell();
    let result = Arc::new(AtomicU64::new(0));
    let r = Arc::clone(&result);
    let device = spawn(move || {
        while a.test_load(Acquire) < 1 {
            spin_loop();
        }
        assert_eq!(r.load(Ordering::Relaxed), 42);
    });
    c.test_store(1, Release);
    let gap = loop {
        if let Some(g) = db.poll().unwrap() {
            break g;
        }
    };
    result.store(42, Relaxed);
    gap.close();
    device.join().unwrap();
}
