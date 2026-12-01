use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
#[cfg(test)]
use crate::f::impl_gap_guard_write_in_place::tests::setup_doorbell::setupDoorbell;

#[test]
fn poll_without_gap() {
    let (mut db, _c, _a) = setupDoorbell();
    assert!(db.poll().unwrap().is_none());
    assert_eq!(db.acked(), 0);
}
