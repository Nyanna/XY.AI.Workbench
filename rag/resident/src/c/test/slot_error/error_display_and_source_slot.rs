use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::slot_error::SlotError;
use std::string::ToString;
use crate::a::addr_layout_error::AddrLayoutError::Overflow;
use crate::c::slot_error::SlotError::Addr;

#[test]
fn error_display_and_sourceSlot() {
    let e = Addr(Overflow);
    assert!(! e.to_string().is_empty());
    assert!(std::error::Error::source(& e).is_some());
    assert!(! SlotError::InvalidDimension.to_string().is_empty());
    assert!(std::error::Error::source(& SlotError::InvalidDimension).is_none());
}
