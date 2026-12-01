use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;

impl StateEviction {
    pub(crate) fn occupancy(&self, tier: TierEviction) -> u64 {
        self.live_bytes(tier).saturating_add(self.deferred_bytes(tier))
    }
}
