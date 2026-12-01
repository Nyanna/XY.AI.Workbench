use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
use crate::b::normalize_device_transfer::normalizeDeviceTransfer;

#[test]
fn normalize_sorts_and_dedups() {
    assert_eq!(
        normalizeDeviceTransfer(& [idDevice(5), idDevice(1), idDevice(5), idDevice(3), idDevice(1)]), vec![idDevice(1), idDevice(3), idDevice(5)]
    );
    assert!(normalizeDeviceTransfer(& []).is_empty());
}
