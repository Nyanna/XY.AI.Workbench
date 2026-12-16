use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::precision_error::PrecisionError;
use std::fmt;

impl Display for PrecisionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "precision {} has no scoring kernel", self.0)
    }
}
