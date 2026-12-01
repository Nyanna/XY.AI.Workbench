use crate::e::abort::Abort;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;
use std::default::Default;
use std::time::Instant;

impl Eviction {
    pub(crate) fn tick(&self, now: Instant) -> EvictionOutcome {
        let _serial = lock(&self.evict_lock);
        let mut total = EvictionOutcome::default();
        for tier in TierEviction::ALL {
            total.merge(self.idle_locked(tier, now));
            if total.aborted.is_some() {
                break;
            }
            total.merge(self.pressure_locked(tier));
            if total.aborted.is_some() {
                break;
            }
        }
        total
    }
}
