use crate::e::abort::Abort;
use crate::a::evict_key::EvictKey;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use std::iter::Extend;

impl EvictionOutcome {
    pub(crate) fn merge(&mut self, other: EvictionOutcome) {
        self.decisions.extend(other.decisions);
        self.skipped.extend(other.skipped);
        if self.aborted.is_none() {
            self.aborted = other.aborted;
        }
    }
}

#[cfg(test)]
#[path = "test/impl_eviction_outcome_merge.rs"]
mod tests;
