use crate::a::tier_budget::TierBudget;

impl TierBudget {
    pub(crate) fn new(total: u64, reserve: u64, headroom: u64) -> Self {
        TierBudget {
            total,
            reserve,
            headroom,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_tier_budget_new.rs"]
mod tests;
