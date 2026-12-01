use crate::e::state_eviction::StateEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;

impl StateEviction {
    pub(crate) fn usable(&self, tier: TierEviction) -> u64 {
        self.budgets[tier.index()].usable()
    }
}
