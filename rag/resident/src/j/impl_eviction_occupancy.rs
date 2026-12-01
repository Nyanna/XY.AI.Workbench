use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;

impl Eviction {
    pub(crate) fn occupancy(&self, tier: TierEviction) -> u64 {
        lock(&self.state).occupancy(tier)
    }
}
