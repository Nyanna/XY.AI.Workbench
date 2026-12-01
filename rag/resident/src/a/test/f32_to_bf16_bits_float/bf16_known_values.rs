use crate::a::f32_to_bf16_bits_float::f32_to_bf16_bitsFloat;

#[test]
fn bf16_known_values() {
    assert_eq!(f32_to_bf16_bitsFloat(1.0), 0x3F80);
    assert_eq!(f32_to_bf16_bitsFloat(-1.0), 0xBF80);
    assert_eq!(f32_to_bf16_bitsFloat(0.0), 0);
    assert_eq!(f32_to_bf16_bitsFloat(-0.0), 0x8000);
    assert_eq!(f32_to_bf16_bitsFloat(f32::from_bits(0x3F80_8000)), 0x3F80);
    assert_eq!(f32_to_bf16_bitsFloat(f32::from_bits(0x3F81_8000)), 0x3F82);
    assert_eq!(f32_to_bf16_bitsFloat(f32::from_bits(0x3F80_8001)), 0x3F81);
    assert_eq!(f32_to_bf16_bitsFloat(f32::from_bits(0x3F80_7FFF)), 0x3F80);
    assert_eq!(f32_to_bf16_bitsFloat(f32::MAX), 0x7F80);
    assert_eq!(f32_to_bf16_bitsFloat(f32::INFINITY), 0x7F80);
    assert_eq!(f32_to_bf16_bitsFloat(f32::NEG_INFINITY), 0xFF80);
    assert_eq!(f32_to_bf16_bitsFloat(f32::NAN), 0x7FC0);
    assert_eq!(f32_to_bf16_bitsFloat(-f32::NAN), 0xFFC0);
    assert_eq!(f32_to_bf16_bitsFloat(f32::from_bits(0x7F80_0001)), 0x7FC0);
    assert_eq!(f32_to_bf16_bitsFloat(f32::from_bits(1)), 0);
}
