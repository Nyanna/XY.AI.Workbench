use crate::a::mask_value::MASK_VALUE;
use crate::a::f32_to_bf16_bits_float::f32_to_bf16_bitsFloat;
use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;

#[test]
fn mask_padding_is_finite_and_nonzero_in_all_dtypes() {
    assert_ne!(f32_to_f16_bitsFloat(MASK_VALUE) & 0x7fff, 0);
    assert_ne!(f32_to_f16_bitsFloat(MASK_VALUE) & 0x7c00, 0x7c00);
    assert_ne!(f32_to_bf16_bitsFloat(MASK_VALUE) & 0x7fff, 0);
    assert_ne!(f32_to_bf16_bitsFloat(MASK_VALUE) & 0x7f80, 0x7f80);
}
