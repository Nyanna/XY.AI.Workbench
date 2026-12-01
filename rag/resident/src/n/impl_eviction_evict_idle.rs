use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;
use std::time::Instant;

impl Eviction {
    pub(crate) fn evict_idle(&self, tier: TierEviction, now: Instant) -> EvictionOutcome {
        let _serial = lock(&self.evict_lock);
        self.idle_locked(tier, now)
    }
}
