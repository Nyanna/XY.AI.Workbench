use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::atomic::Ordering::Release;
use std::sync::atomic::Ordering;

#[test]
fn open_gap_during_unwind_does_not_ack_or_double_panic() {
    let (mut db, c, a) = setupDoorbell();
    c.test_store(1, Release);
    let r = catch_unwind(
        AssertUnwindSafe(|| {
            let _gap = db.poll().unwrap().unwrap();
            panic!("boom");
        }),
    );
    assert!(r.is_err());
    assert_eq!(a.test_load(Ordering::Acquire), 0);
}
