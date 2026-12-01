use crate::a::precision_error::PrecisionError;
use std::fmt;

impl fmt::Display for PrecisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "precision {} has no scoring kernel", self.0)
    }
}
