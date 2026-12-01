use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;

impl Eviction {
    pub(crate) fn deferred_bytes(&self, tier: TierEviction) -> u64 {
        lock(&self.state).deferred_bytes(tier)
    }
}
