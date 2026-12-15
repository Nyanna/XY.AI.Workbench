use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use std::result::Result::Err;

#[test]
fn class_constants_and_custom() {
    assert_eq!(SlotClass::C32.max_tokens(), 32);
    assert_eq!(SlotClass::C64.max_tokens(), 64);
    assert_eq!(SlotClass::C128.max_tokens(), 128);
    assert_eq!(SlotClass::custom(32).unwrap(), SlotClass::C32);
    assert_eq!(SlotClass::custom(65_535).unwrap().max_tokens(), 65_535);
    assert_eq!(SlotClass::custom(0), Err(SlotError::InvalidClass { max_tokens : 0 }));
    assert_eq!(
        SlotClass::custom(65_536), Err(SlotError::InvalidClass { max_tokens : 65_536 })
    );
}
