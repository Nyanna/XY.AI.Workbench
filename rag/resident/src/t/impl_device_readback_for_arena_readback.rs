use crate::a::addr::Addr;
use crate::a::readback_error::ReadbackError;
use crate::b::device_readback::DeviceReadback;
use crate::t::arena_readback::ArenaReadback;
use std::convert::TryFrom;
use std::result::Result;
use std::string::ToString;

impl DeviceReadback for ArenaReadback {
    fn read_back(&self, addr: Addr, dst: &mut [u8]) -> Result<(), ReadbackError> {
        let offset = addr
            .0
            .checked_sub(self.base)
            .and_then(|offset| usize::try_from(offset).ok())
            .ok_or_else(|| ReadbackError(format!("address {:#x} lies before the arena", addr.0)))?;
        self.region.read(offset, dst).map_err(|e| ReadbackError(e.to_string()))
    }
}

#[cfg(test)]
#[path = "test/impl_device_readback_for_arena_readback.rs"]
mod tests;
