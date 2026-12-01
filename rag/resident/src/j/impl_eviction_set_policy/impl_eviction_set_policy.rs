use crate::i::eviction::Eviction;
use crate::a::eviction_policy::EvictionPolicy;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;

impl Eviction {
    pub(crate) fn set_policy(&self, tier: TierEviction, policy: EvictionPolicy) {
        lock(&self.state).policies[tier.index()] = policy.sanitized(tier);
    }
}
