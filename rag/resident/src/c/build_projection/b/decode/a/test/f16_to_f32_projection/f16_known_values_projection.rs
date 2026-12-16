use crate::c::build_projection::b::decode::a::f16_to_f32_projection::f16_to_f32Projection;

#[test]
fn f16_known_valuesProjection() {
    assert_eq!(f16_to_f32Projection(0x3c00), 1.0);
    assert_eq!(f16_to_f32Projection(0xc000), - 2.0);
    assert_eq!(f16_to_f32Projection(0x7bff), 65504.0);
    assert_eq!(f16_to_f32Projection(0x0001), 2f32.powi(- 24));
    assert!(f16_to_f32Projection(0x8000).is_sign_negative());
    assert_eq!(f16_to_f32Projection(0x8000), 0.0);
    assert_eq!(f16_to_f32Projection(0x7c00), f32::INFINITY);
    assert_eq!(f16_to_f32Projection(0xfc00), f32::NEG_INFINITY);
    assert!(f16_to_f32Projection(0x7e00).is_nan());
}
