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
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;
use std::thread::spawn;

#[test]
fn release_acquire_message_passing() {
    let (mut db, c, _a) = setupDoorbell();
    let data = Arc::new(AtomicU64::new(0));
    let d = Arc::clone(&data);
    let t = spawn(move || {
        for i in 1..=2000u64 {
            d.store(i, Relaxed);
            c.test_store(i, Release);
        }
    });
    let mut seen = 0;
    while seen < 2000 {
        if let Some(gap) = db.poll().unwrap() {
            assert!(data.load(Ordering::Relaxed) >= gap.last());
            seen = gap.last();
            gap.close();
        }
    }
    t.join().unwrap();
}
