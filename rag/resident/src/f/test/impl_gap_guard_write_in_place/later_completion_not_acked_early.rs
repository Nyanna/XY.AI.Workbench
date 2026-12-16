use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::sync::atomic::Ordering::Release;
use std::sync::atomic::Ordering;

#[test]
fn later_completion_not_acked_early() {
    let (mut db, c, a) = setupDoorbell();
    c.test_store(2, Release);
    let gap = db.poll().unwrap().unwrap();
    c.test_store(3, Release);
    gap.close();
    assert_eq!(a.test_load(Ordering::Acquire), 2);
    let gap = db.poll().unwrap().unwrap();
    assert_eq!(gap.last(), 3);
    gap.close();
}
