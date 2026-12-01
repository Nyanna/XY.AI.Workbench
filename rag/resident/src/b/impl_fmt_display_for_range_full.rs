use crate::a::range_full::RangeFull;
use std::fmt;

impl fmt::Display for RangeFull {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "range full: requested {} bytes, {} remaining", self.requested, self.remaining)
    }
}
