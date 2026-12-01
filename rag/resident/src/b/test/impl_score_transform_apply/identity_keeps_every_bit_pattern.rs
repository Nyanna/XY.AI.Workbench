use crate::a::score_transform::ScoreTransform;

#[test]
fn identity_keeps_every_bit_pattern() {
    for s in [0.0f32, -0.0, 1.5, -2.5, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(ScoreTransform::Identity.apply(s).to_bits(), s.to_bits());
    }
    assert!(ScoreTransform::Identity.apply(f32::NAN).is_nan());
}
