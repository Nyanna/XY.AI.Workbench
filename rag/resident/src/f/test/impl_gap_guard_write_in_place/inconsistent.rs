use std::sync::atomic::Ordering::Release;
use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn inconsistent() {
    let (mut db, c, a) = setupDoorbell();
    c.test_store(3, Release);
    a.test_store(5, Release);
    assert_eq!(
        db.poll().err(), Some(DoorbellError::Inconsistent { completed : 3, acked : 5 })
    );
    assert_eq!(c.test_load(Ordering::Acquire), 3);
    assert_eq!(a.test_load(Ordering::Acquire), 5);
}
