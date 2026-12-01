use crate::i::device_transfer::DeviceTransfer;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn device_transfer_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<DeviceTransfer>();
}
