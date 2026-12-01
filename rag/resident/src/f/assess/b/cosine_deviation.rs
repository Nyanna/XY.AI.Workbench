use crate::a::length_mismatch::LengthMismatch;
use crate::f::assess::a::check_lengths::check_lengths;
use crate::f::assess::a::norm::norm;
use std::convert::From;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn cosine_deviation(reference: &[f32], candidate: &[f32]) -> Result<f64, LengthMismatch> {
    check_lengths(reference, candidate)?;
    let na = norm(reference);
    let nb = norm(candidate);
    if na == 0.0 || nb == 0.0 {
        return Ok(1.0);
    }
    let dot: f64 = reference
        .iter()
        .zip(candidate)
        .map(|(a, b)| f64::from(*a) * f64::from(*b))
        .sum();
    let d = 1.0 - dot / (na * nb);
    if d.is_nan() {
        return Ok(1.0);
    }
    Ok(d.max(0.0))
}
