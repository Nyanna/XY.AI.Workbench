use crate::a::align_up_device_transfer::align_upDeviceTransfer;
use crate::l::impl_device_transfer_gather::b::pack_run::a::place::place;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn align_up_and_place() {
    assert_eq!(align_upDeviceTransfer(0, 16), Some(0));
    assert_eq!(align_upDeviceTransfer(1, 16), Some(16));
    assert_eq!(align_upDeviceTransfer(16, 16), Some(16));
    assert_eq!(align_upDeviceTransfer(17, 1), Some(17));
    assert_eq!(align_upDeviceTransfer(u64::MAX, 16), None);
    assert_eq!(place(0, 64, 16, 64), Some(0));
    assert_eq!(place(0, 65, 16, 64), None);
    assert_eq!(place(10, 48, 16, 64), Some(16));
    assert_eq!(place(10, 49, 16, 64), None);
    assert_eq!(place(60, 0, 16, 64), Some(64));
    assert_eq!(place(65, 0, 16, 64), None);
    assert_eq!(place(0, u64::MAX, 16, 64), None);
}
