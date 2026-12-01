use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;

impl Eviction {
    pub(crate) fn relieve_pressure(&self, tier: TierEviction) -> EvictionOutcome {
        let _serial = lock(&self.evict_lock);
        self.pressure_locked(tier)
    }
}
