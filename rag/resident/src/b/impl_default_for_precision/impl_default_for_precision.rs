use crate::a::precision::Precision;
use std::default::Default;

impl Default for Precision {
    fn default() -> Self {
        Precision::MOST_PRECISE
    }
}
