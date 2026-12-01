use crate::a::evict_key::EvictKey;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl StateEviction {
    pub(crate) fn live_bytes(&self, tier: TierEviction) -> u64 {
        self.entries
            .values()
            .filter(|t| t.spec.tier == tier)
            .fold(0u64, |acc, t| acc.saturating_add(t.spec.size))
    }
}
