use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::range_full::RangeFull;
use std::fmt;

impl Display for RangeFull {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "range full: requested {} bytes, {} remaining", self.requested, self.remaining)
    }
}
