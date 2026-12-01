use crate::a::length_mismatch::LengthMismatch;
use crate::f::assess::b::cosine_deviation::cosine_deviation;
use crate::f::assess::a::is_noise::is_noise::is_noise;
use crate::f::assess::b::relative_error::relative_error;
use crate::f::assess::b::top_k_overlap::top_k_overlap;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn metric_basics() {
    let a = [1.0f32, 2.0, 3.0];
    assert_eq!(cosine_deviation(&a, &a).unwrap(), 0.0);
    assert_eq!(cosine_deviation(&[], &[]).unwrap(), 1.0);
    assert_eq!(cosine_deviation(&[0.0], &a[..1]).unwrap(), 1.0);
    assert_eq!(cosine_deviation(&a, &a[..2]), Err(LengthMismatch { left: 3, right: 2 }));
    assert!(is_noise(1e-7) && !is_noise(1e-6));
    assert_eq!(relative_error(&a, &a).unwrap(), 0.0);
    assert_eq!(relative_error(&[0.0, 0.0], &[0.0, 0.0]).unwrap(), 0.0);
    assert_eq!(relative_error(&[0.0, 0.0], &[1.0, 0.0]).unwrap(), f64::INFINITY);
    assert_eq!(top_k_overlap(&a, &a, 2).unwrap(), 1.0);
    assert_eq!(top_k_overlap(&a, &[3.0, 2.0, 1.0], 1).unwrap(), 0.0);
    assert_eq!(top_k_overlap(&a, &a, 0).unwrap(), 1.0);
    assert_eq!(top_k_overlap(&[], &[], 3).unwrap(), 1.0);
}
