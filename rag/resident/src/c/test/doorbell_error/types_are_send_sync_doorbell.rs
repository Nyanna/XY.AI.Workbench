use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncDoorbell() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<DoorbellCell>();
    assert_send_sync::<Doorbell>();
    assert_send_sync::<DoorbellError>();
}
