use std::sync::atomic::Ordering::Release;
use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::sync::atomic::Ordering;

#[test]
fn close_then_new_poll() {
    let (mut db, c, a) = setupDoorbell();
    c.test_store(2, Release);
    db.poll().unwrap().unwrap().close();
    assert!(db.poll().unwrap().is_none());
    c.test_store(4, Release);
    let gap = db.poll().unwrap().unwrap();
    assert_eq!((gap.first(), gap.last(), gap.len()), (3, 4, 2));
    gap.close();
    assert_eq!(a.test_load(Ordering::Acquire), 4);
}
