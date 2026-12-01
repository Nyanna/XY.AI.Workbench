use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;

#[test]
fn f16_known_valuesFloat() {
    assert_eq!(f32_to_f16_bitsFloat(1.0), 0x3C00);
    assert_eq!(f32_to_f16_bitsFloat(-2.0), 0xC000);
    assert_eq!(f32_to_f16_bitsFloat(0.0), 0x0000);
    assert_eq!(f32_to_f16_bitsFloat(-0.0), 0x8000);
    assert_eq!(f32_to_f16_bitsFloat(65504.0), 0x7BFF);
    assert_eq!(f32_to_f16_bitsFloat(f32::from_bits(0x477F_EFFF)), 0x7BFF);
    assert_eq!(f32_to_f16_bitsFloat(65520.0), 0x7C00);
    assert_eq!(f32_to_f16_bitsFloat(1e10), 0x7C00);
    assert_eq!(f32_to_f16_bitsFloat(-1e10), 0xFC00);
    assert_eq!(f32_to_f16_bitsFloat(f32::INFINITY), 0x7C00);
    assert_eq!(f32_to_f16_bitsFloat(f32::NEG_INFINITY), 0xFC00);
    assert_eq!(f32_to_f16_bitsFloat(f32::NAN), 0x7E00);
    assert_eq!(f32_to_f16_bitsFloat(-f32::NAN), 0xFE00);
    assert_eq!(f32_to_f16_bitsFloat(f32::from_bits(0x7F80_0001)), 0x7E00);
    assert_eq!(f32_to_f16_bitsFloat(f32::from_bits(0x7FBF_FFFF)), 0x7E00);
    assert_eq!(f32_to_f16_bitsFloat(2f32.powi(-24)), 0x0001);
    assert_eq!(f32_to_f16_bitsFloat(2f32.powi(-25)), 0x0000);
    assert_eq!(f32_to_f16_bitsFloat(f32::from_bits(2f32.powi(-25).to_bits() + 1)), 0x0001);
    assert_eq!(f32_to_f16_bitsFloat(3.0 * 2f32.powi(-25)), 0x0002);
    assert_eq!(f32_to_f16_bitsFloat(2f32.powi(-14)), 0x0400);
    assert_eq!(f32_to_f16_bitsFloat(-2f32.powi(-30)), 0x8000);
    assert_eq!(f32_to_f16_bitsFloat(f32::MIN_POSITIVE / 2.0), 0x0000);
}
