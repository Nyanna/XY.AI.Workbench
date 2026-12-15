use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::a::eviction_policy::EvictionPolicy;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::cmp::PartialOrd;
use std::iter::Iterator;
use std::time::Instant;
use std::vec::Vec;
use crate::a::evict_reason::EvictReason::Idle;

impl Eviction {
    pub(crate) fn idle_locked(&self, tier: TierEviction, now: Instant) -> EvictionOutcome {
        let keys = {
            let st = lock(&self.state);
            let idle = st.policies[tier.index()].idle;
            let mut keys: Vec<EvictKey> = st
                .entries
                .iter()
                .filter(|(_, t)| {
                    t.eligible(tier)
                        && now.saturating_duration_since(t.last_used) >= idle
                })
                .map(|(k, _)| *k)
                .collect();
            keys.sort();
            keys
        };
        self.run(tier, keys, Idle)
    }
}
