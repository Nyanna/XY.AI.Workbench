use crate::c::slot_error::SlotError::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::slot_error::SlotError;
use std::convert::From;

impl From<AddrLayoutError> for SlotError {
    fn from(e: AddrLayoutError) -> Self {
        Addr(e)
    }
}
