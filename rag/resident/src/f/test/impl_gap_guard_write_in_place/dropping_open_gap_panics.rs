use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Release;

#[test]
#[should_panic(expected = "without close")]
fn dropping_open_gap_panics() {
    let (mut db, c, _a) = setupDoorbell();
    c.test_store(1, Release);
    let _gap = db.poll().unwrap().unwrap();
}
