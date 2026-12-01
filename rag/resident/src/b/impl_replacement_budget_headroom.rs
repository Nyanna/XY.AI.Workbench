use crate::a::replacement_budget::ReplacementBudget;
use std::convert::From;

impl ReplacementBudget {
    pub(crate) fn headroom(&self) -> u64 {
        u64::from(self.replacements).saturating_mul(self.largest_segment)
    }
}
