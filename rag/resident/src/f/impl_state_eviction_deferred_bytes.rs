use crate::c::deferred_eviction::DeferredEviction;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl StateEviction {
    pub(crate) fn deferred_bytes(&self, tier: TierEviction) -> u64 {
        self.deferred
            .iter()
            .filter(|d| d.tier == tier)
            .fold(0u64, |acc, d| acc.saturating_add(d.bytes))
    }
}
