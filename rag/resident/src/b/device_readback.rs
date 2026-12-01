use crate::a::addr::Addr;
use crate::a::readback_error::ReadbackError;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// Replaceable device readback. Reads `dst.len()` bytes starting at the device address.
pub(crate) trait DeviceReadback: Send + Sync {
    fn read_back(&self, addr: Addr, dst: &mut [u8]) -> Result<(), ReadbackError>;
}
