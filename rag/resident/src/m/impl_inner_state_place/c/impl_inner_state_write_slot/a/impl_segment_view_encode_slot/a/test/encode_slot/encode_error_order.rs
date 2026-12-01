use crate::a::d_type::DType;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::a::encode_slot::encode_slot;
use std::result::Result::Err;

#[test]
fn encode_error_order() {
    let class = SlotClass::custom(2).unwrap();
    assert_eq!(
        encode_slot(class, 0, DType::U8, 9, & []), Err(SlotError::InvalidDimension)
    );
    assert_eq!(
        encode_slot(class, 2, DType::U8, 9, & []), Err(SlotError::UnsupportedDType {
        dtype : DType::U8 })
    );
    assert_eq!(
        encode_slot(class, 2, DType::F32, 3, & []), Err(SlotError::TooManyTokens { tokens
        : 3, max : 2 })
    );
    assert_eq!(
        encode_slot(class, 2, DType::F32, 2, & [1.0]), Err(SlotError::ValueCountMismatch
        { expected : 4, got : 1 })
    );
    for dt in [DType::U32, DType::I64] {
        assert!(
            matches!(encode_slot(class, 2, dt, 0, & []), Err(SlotError::UnsupportedDType
            { .. }))
        );
    }
}
