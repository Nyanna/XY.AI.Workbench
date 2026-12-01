use crate::h::expansion_control::ExpansionControl;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncBackpressure() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<ExpansionControl>();
}
