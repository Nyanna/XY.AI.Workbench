use crate::c::build_projection::b::decode::a::bf16_to_f32_projection::bf16_to_f32Projection;

#[test]
fn bf16_conversion() {
    assert_eq!(bf16_to_f32Projection(0x3f80), 1.0);
    assert_eq!(bf16_to_f32Projection(0xc000), - 2.0);
    assert_eq!(bf16_to_f32Projection(0x7f80), f32::INFINITY);
    assert!(bf16_to_f32Projection(0x7fc0).is_nan());
    assert_eq!(bf16_to_f32Projection(0x0001).to_bits(), 0x0001_0000);
}
