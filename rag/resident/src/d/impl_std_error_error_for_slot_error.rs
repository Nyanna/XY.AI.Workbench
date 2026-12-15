use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::slot_error::SlotError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::slot_error::SlotError::Addr;
use std::error::Error;

impl Error for SlotError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Addr(e) => Some(e),
            _ => None,
        }
    }
}
