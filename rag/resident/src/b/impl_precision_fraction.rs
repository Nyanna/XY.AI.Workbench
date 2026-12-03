use crate::a::precision::Precision;
use std::convert::From;

impl Precision {
    /// Position on the [0, 1] scale of the calibration.
    pub(crate) fn fraction(self) -> f64 {
        f64::from(self.0) / f64::from(u8::MAX)
    }
}

#[cfg(test)]
#[path = "test/impl_precision_fraction.rs"]
mod tests;
