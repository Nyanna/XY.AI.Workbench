use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::eviction_policy::EvictionPolicy;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;
use std::default::Default;
use std::vec::Vec;
use crate::a::evict_reason::EvictReason::Pressure;

impl Eviction {
    pub(crate) fn pressure_locked(&self, tier: TierEviction) -> EvictionOutcome {
        let keys = {
            let st = lock(&self.state);
            let policy = st.policies[tier.index()];
            let usable = st.usable(tier) as f64;
            let occupancy = st.occupancy(tier);
            if occupancy as f64 <= policy.high * usable {
                return EvictionOutcome::default();
            }
            let target = policy.low * usable;
            let mut projected = occupancy;
            let mut keys = Vec::new();
            for (key, bytes) in st.victims(tier) {
                if projected as f64 <= target {
                    break;
                }
                keys.push(key);
                projected = projected.saturating_sub(bytes);
            }
            keys
        };
        self.run(tier, keys, Pressure)
    }
}
