use crate::a::score_transform::ScoreTransform;

#[test]
fn neg_root_restores_negative_distance() {
    assert_eq!(ScoreTransform::NegRoot.apply(-4.0), -2.0);
    assert_eq!(ScoreTransform::NegRoot.apply(-0.0), 0.0);
    assert_eq!(ScoreTransform::NegRoot.apply(f32::NEG_INFINITY), f32::NEG_INFINITY);
    assert!(ScoreTransform::NegRoot.apply(f32::NAN).is_nan());
    assert_eq!(ScoreTransform::NegRoot.apply(1e-9), 0.0);
}
