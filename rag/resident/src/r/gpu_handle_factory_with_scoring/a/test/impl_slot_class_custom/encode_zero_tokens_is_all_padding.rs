use crate::a::d_type_d::DTypeD;
use crate::a::mask_value::MASK_VALUE;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::a::encode_slot::encode_slot;
use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;

#[test]
fn encode_zero_tokens_is_all_padding() {
    let class = SlotClass::custom(2).unwrap();
    let bytes = encode_slot(class, 2, DTypeD::F16, 0, &[]).unwrap();
    assert_eq!(bytes.len(), 2 * 2 * 2);
    let mask = f32_to_f16_bitsFloat(MASK_VALUE).to_le_bytes();
    for chunk in bytes.chunks(2) {
        assert_eq!(chunk, mask);
    }
}
