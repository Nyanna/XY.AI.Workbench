use crate::a::align_up_device_transfer::align_upDeviceTransfer;
use std::option::Option;

/// Start offset for an entry of `len` bytes behind `cur`, if it fits into `limit` bytes.
pub(crate) fn place(cur: u64, len: u64, align: u64, limit: u64) -> Option<u64> {
    let off = align_upDeviceTransfer(cur, align)?;
    (off.checked_add(len)? <= limit).then_some(off)
}

#[cfg(test)]
#[path = "test/place.rs"]
mod tests;
