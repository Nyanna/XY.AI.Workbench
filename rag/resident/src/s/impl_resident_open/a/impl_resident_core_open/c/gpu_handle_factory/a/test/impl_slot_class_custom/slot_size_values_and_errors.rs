use crate::a::d_type::DType;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::d::slot_size::slot_size;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn slot_size_values_and_errors() {
    assert_eq!(slot_size(SlotClass::C32, 128, DType::F16), Ok(8192));
    assert_eq!(slot_size(SlotClass::C32, 128, DType::F32), Ok(16384));
    assert_eq!(slot_size(SlotClass::C32, 1, DType::U8), Ok(32));
    assert_eq!(
        slot_size(SlotClass::C32, 0, DType::F32), Err(SlotError::InvalidDimension)
    );
    assert_eq!(
        slot_size(SlotClass::C128, u32::MAX, DType::F32),
        Err(SlotError::SlotSizeOverflow)
    );
    let huge = SlotClass::custom(65_535).unwrap();
    assert_eq!(slot_size(huge, u32::MAX, DType::I64), Err(SlotError::SlotSizeOverflow));
    assert_eq!(
        slot_size(SlotClass::C32, 134_217_728, DType::F32),
        Err(SlotError::SlotSizeOverflow)
    );
    assert_eq!(
        slot_size(SlotClass::C32, 33_554_431, DType::F32), Ok(32 * 33_554_431 * 4)
    );
}
