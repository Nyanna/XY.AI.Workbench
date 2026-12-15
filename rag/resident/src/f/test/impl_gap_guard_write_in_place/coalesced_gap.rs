use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Release;

#[test]
fn coalesced_gap() {
    let (mut db, c, _a) = setupDoorbell();
    c.test_store(5, Release);
    let gap = db.poll().unwrap().unwrap();
    assert_eq!((gap.first(), gap.last(), gap.len()), (1, 5, 5));
    gap.close();
    assert_eq!(db.acked(), 5);
}
