use std::option::Option;

pub(crate) fn align_upDeviceTransfer(value: u64, align: u64) -> Option<u64> {
    let mask = align - 1;
    value.checked_add(mask).map(|v| v & !mask)
}
