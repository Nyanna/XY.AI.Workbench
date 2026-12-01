use crate::b::index_error::IndexError;
use crate::b::payload_index::PayloadIndex;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncIndex() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<StampSignal>();
    assert_send_sync::<StampObserver>();
    assert_send_sync::<PayloadIndex>();
    assert_send_sync::<IndexError>();
}
