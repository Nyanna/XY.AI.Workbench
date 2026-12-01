use crate::a::selection_error::SelectionError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// Clamps the wish to [0,1]; NaN is rejected, infinities are clamped.
pub(crate) fn clamp_wish(wish: f64) -> Result<f64, SelectionError> {
    if wish.is_nan() {
        return Err(SelectionError::InvalidPrecision);
    }
    Ok(if wish < 0.0 {
        0.0
    } else if wish > 1.0 {
        1.0
    } else {
        wish
    })
}

#[cfg(test)]
#[path = "test/clamp_wish.rs"]
mod tests;
