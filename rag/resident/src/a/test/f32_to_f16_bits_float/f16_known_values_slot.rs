use crate::a::mask_value::MASK_VALUE;
use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;

#[test]
fn f16_known_valuesSlot() {
    assert_eq!(f32_to_f16_bitsFloat(0.0), 0x0000);
    assert_eq!(f32_to_f16_bitsFloat(- 0.0), 0x8000);
    assert_eq!(f32_to_f16_bitsFloat(1.0), 0x3c00);
    assert_eq!(f32_to_f16_bitsFloat(- 2.0), 0xc000);
    assert_eq!(f32_to_f16_bitsFloat(65504.0), 0x7bff);
    assert_eq!(f32_to_f16_bitsFloat(65520.0), 0x7c00);
    assert_eq!(f32_to_f16_bitsFloat(1.0e9), 0x7c00);
    assert_eq!(f32_to_f16_bitsFloat(f32::NEG_INFINITY), 0xfc00);
    assert_eq!(f32_to_f16_bitsFloat(f32::from_bits(0x3380_0000)), 0x0001);
    assert_eq!(f32_to_f16_bitsFloat(MASK_VALUE), 0xf0e2);
    assert_eq!(f32_to_f16_bitsFloat(1.0e-10), 0x0000);
    let nan = f32_to_f16_bitsFloat(f32::NAN);
    assert_eq!(nan & 0x7c00, 0x7c00);
    assert_ne!(nan & 0x03ff, 0);
    let tiny_nan = f32_to_f16_bitsFloat(f32::from_bits(0x7f80_0001));
    assert_ne!(tiny_nan & 0x03ff, 0);
}
