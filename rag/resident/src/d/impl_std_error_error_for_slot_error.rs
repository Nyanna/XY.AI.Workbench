use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::slot_error::SlotError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for SlotError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SlotError::Addr(e) => Some(e),
            _ => None,
        }
    }
}
