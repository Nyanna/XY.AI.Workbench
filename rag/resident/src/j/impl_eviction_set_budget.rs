use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;

impl Eviction {
    pub(crate) fn set_budget(&self, tier: TierEviction, budget: TierBudget) {
        lock(&self.state).budgets[tier.index()] = budget;
    }
}
