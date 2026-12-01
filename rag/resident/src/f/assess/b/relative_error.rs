use crate::a::length_mismatch::LengthMismatch;
use crate::f::assess::a::check_lengths::check_lengths;
use crate::f::assess::a::norm::norm;
use std::convert::From;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn relative_error(reference: &[f32], candidate: &[f32]) -> Result<f64, LengthMismatch> {
    check_lengths(reference, candidate)?;
    let dist = reference
        .iter()
        .zip(candidate)
        .map(|(r, c)| {
            let d = f64::from(*c) - f64::from(*r);
            d * d
        })
        .sum::<f64>()
        .sqrt();
    let nr = norm(reference);
    if nr == 0.0 {
        return Ok(if dist == 0.0 { 0.0 } else { f64::INFINITY });
    }
    Ok(dist / nr)
}
