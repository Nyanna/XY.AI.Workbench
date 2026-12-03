use crate::a::precision::Precision;
use std::default::Default;

impl Default for Precision {
    fn default() -> Self {
        Precision::MOST_PRECISE
    }
}

#[cfg(test)]
#[path = "test/impl_default_for_precision.rs"]
mod tests;
