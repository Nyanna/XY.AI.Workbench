use crate::a::precision::Precision;
use std::convert::From;
use std::option::Option;
use std::option::Option::None;
use std::option::Option::Some;

impl Precision {
    /// Nearest level of a position on the [0, 1] scale; `None` outside it or for NaN.
    pub(crate) fn from_fraction(fraction: f64) -> Option<Precision> {
        if !(0.0..=1.0).contains(&fraction) {
            return None;
        }
        Some(Precision((fraction * f64::from(u8::MAX)).round() as u8))
    }
}

#[cfg(test)]
#[path = "test/impl_precision_from_fraction.rs"]
mod tests;
